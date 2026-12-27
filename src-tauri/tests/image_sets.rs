use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use tempfile::tempdir;

use omamuse_lib::database::repositories::{image_sets, images};
use omamuse_lib::database::{migrations, Database};
use omamuse_lib::error::AppError;
use omamuse_lib::models::{
    GalleryCardKind, GalleryFilters, GalleryQuery, GalleryScope, GallerySort, ImportItemStatus,
    UpdateImageSetInput,
};
use omamuse_lib::services::{image_service, library_service, set_service};
use omamuse_lib::state::AppState;
use omamuse_lib::storage::DerivativeKind;

fn setup() -> (tempfile::TempDir, AppState) {
    let dir = tempdir().expect("tempdir");
    let state = AppState::initialize(dir.path()).expect("initialize app state");
    (dir, state)
}

fn save_png(path: &Path, width: u32, height: u32, color: [u8; 4]) {
    let mut buffer = RgbaImage::new(width, height);
    for pixel in buffer.pixels_mut() {
        *pixel = Rgba(color);
    }
    let mut file = File::create(path).expect("create png");
    DynamicImage::ImageRgba8(buffer)
        .write_to(&mut file, ImageFormat::Png)
        .expect("write png");
}

fn make_sources(prefix: &str, count: usize) -> (tempfile::TempDir, Vec<PathBuf>) {
    let dir = tempdir().expect("source dir");
    let seed: u32 = prefix.bytes().map(|b| b as u32).sum::<u32>() * 19;
    let mut paths = Vec::new();
    for index in 0..count {
        let path = dir.path().join(format!("{prefix}-{index}.png"));
        let i = index as u32;
        let color = [
            ((seed + i * 45) % 256) as u8,
            ((80 + seed / 3 + i * 35) % 256) as u8,
            ((160 + seed / 5 + i * 25) % 256) as u8,
            255,
        ];
        save_png(
            &path,
            20 + index as u32 * 10 + (seed % 7),
            10 + index as u32 * 5 + (seed % 3),
            color,
        );
        paths.push(path);
    }
    (dir, paths)
}

fn id_set(page: &omamuse_lib::models::GalleryPage) -> BTreeSet<String> {
    page.items.iter().map(|item| item.id.clone()).collect()
}

fn base_query(scope: GalleryScope) -> GalleryQuery {
    GalleryQuery {
        scope,
        collection_id: None,
        folder_id: None,
        filters: GalleryFilters::default(),
        sort: GallerySort::Recent,
        offset: 0,
        limit: 100,
    }
}

fn count_files(dir: &Path) -> usize {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_type().map(|kind| kind.is_file()).unwrap_or(false))
                .count()
        })
        .unwrap_or(0)
}

#[test]
fn single_import_stays_single_and_multiple_import_creates_ordered_set() {
    let (_dir, state) = setup();
    let (_single_src, single_paths) = make_sources("single", 1);
    let single = image_service::import_files_with_title(
        &state.db,
        state.storage.as_ref(),
        &single_paths,
        None,
        Some("ignored for single"),
    )
    .expect("single import");
    assert_eq!(single.imported, 1);
    assert_eq!(single.set_id, None);
    let single_id = single.items[0].image_id.clone().expect("single id");

    let all_single = library_service::list_gallery_images(&state.db, &base_query(GalleryScope::All))
        .expect("gallery");
    assert_eq!(all_single.total, 1);
    assert_eq!(all_single.items[0].kind, GalleryCardKind::Image);
    assert_eq!(all_single.items[0].id, single_id);
    assert_eq!(all_single.items[0].cover_image_id, single_id);
    assert_eq!(all_single.items[0].image_count, 1);

    let (_src, paths) = make_sources("batch", 3);
    let report = image_service::import_files_with_title(
        &state.db,
        state.storage.as_ref(),
        &paths,
        None,
        Some("  My Set  "),
    )
    .expect("batch import");
    assert_eq!(report.total, 3);
    assert_eq!(report.imported, 3);
    assert_eq!(report.failed, 0);
    let set_id = report.set_id.clone().expect("set id");
    let imported_ids: Vec<String> = report
        .items
        .iter()
        .map(|item| {
            assert_eq!(item.status, ImportItemStatus::Imported);
            item.image_id.clone().expect("imported image id")
        })
        .collect();

    // Every selected image still has its own image row and managed files.
    assert_eq!(imported_ids.len(), 3);
    for (index, image_id) in imported_ids.iter().enumerate() {
        let image = state
            .db
            .with_conn(|conn| images::get(conn, image_id))
            .expect("member image");
        assert_eq!(image.filename, format!("batch-{index}.png"));
        assert!(state.storage.key_exists(&image.storage_key).expect("original exists"));
        assert!(state
            .storage
            .resolve_derivative(image_id, DerivativeKind::Thumbnail)
            .expect("resolve thumb")
            .is_some());
        assert!(state
            .storage
            .resolve_derivative(image_id, DerivativeKind::Preview)
            .expect("resolve preview")
            .is_some());
    }

    let details = set_service::get_image_set_details(&state.db, &set_id).expect("set details");
    assert_eq!(details.title.as_deref(), Some("My Set"));
    assert_eq!(details.cover_image_id, imported_ids[0]);
    assert_eq!(details.is_favorite, false);
    assert_eq!(details.tags.len(), 0);
    let ordered: Vec<&str> = details.images.iter().map(|image| image.id.as_str()).collect();
    assert_eq!(
        ordered,
        imported_ids.iter().map(String::as_str).collect::<Vec<_>>()
    );

    // Gallery shows the set as one card plus the earlier single image.
    let all = library_service::list_gallery_images(&state.db, &base_query(GalleryScope::All))
        .expect("gallery");
    assert_eq!(all.total, 2);
    let set_card = all
        .items
        .iter()
        .find(|item| item.id == set_id)
        .expect("set card");
    assert_eq!(set_card.kind, GalleryCardKind::Set);
    assert_eq!(set_card.cover_image_id, imported_ids[0]);
    assert_eq!(set_card.image_count, 3);
    assert_eq!(set_card.title.as_deref(), Some("My Set"));
    assert!(all.items.iter().all(|item| item.id != imported_ids[0]));
    assert!(id_set(&all).contains(&single_id));
}

#[test]
fn set_gallery_supports_search_filters_favorites_move_and_details_mutations() {
    let (_dir, state) = setup();
    let collection = library_service::create_collection(&state.db, "UI").expect("collection");
    let folder = library_service::create_folder(&state.db, &collection.id, None, "Refs").expect("folder");
    let (_src, paths) = make_sources("set", 3);
    let report = image_service::import_files_with_title(
        &state.db,
        state.storage.as_ref(),
        &paths,
        Some(&collection.id),
        Some("Alpha Set"),
    )
    .expect("import");
    let set_id = report.set_id.clone().expect("set id");
    let image_ids: Vec<String> = report
        .items
        .iter()
        .map(|item| item.image_id.clone().expect("image id"))
        .collect();

    // Shared metadata + tags on the set.
    let updated = set_service::update_image_set_details(
        &state.db,
        &set_id,
        &UpdateImageSetInput {
            title: Some("Alpha Set".to_string()),
            description: Some("Shared description".to_string()),
            visual_theme: Some("UI".to_string()),
            design_scheme: Some("Nord".to_string()),
            tags: vec!["Minimal".to_string(), "minimal".to_string(), "Dark UI".to_string()],
        },
    )
    .expect("update set");
    assert_eq!(updated.description.as_deref(), Some("Shared description"));
    assert_eq!(updated.tags.len(), 2);
    let tag_names: BTreeSet<&str> = updated.tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(tag_names, ["Dark UI", "Minimal"].into_iter().collect());

    // Rename set.
    let renamed = set_service::rename_image_set(&state.db, &set_id, "Renamed Set").expect("rename");
    assert_eq!(renamed.title.as_deref(), Some("Renamed Set"));

    // Search finds set by shared title/description/tag and by a member filename.
    let mut q = base_query(GalleryScope::All);
    q.filters.search = Some("renamed".to_string());
    let found = library_service::list_gallery_images(&state.db, &q).expect("search title");
    assert_eq!(found.total, 1);
    assert_eq!(found.items[0].id, set_id);

    q.filters.search = Some("shared".to_string());
    let found = library_service::list_gallery_images(&state.db, &q).expect("search description");
    assert_eq!(found.total, 1);

    q.filters.search = Some("minimal".to_string());
    let found = library_service::list_gallery_images(&state.db, &q).expect("search tag");
    assert_eq!(found.total, 1);

    q.filters.search = Some("set-2".to_string());
    let found = library_service::list_gallery_images(&state.db, &q).expect("search member filename");
    assert_eq!(found.total, 1);

    // Shared visual theme/scheme filters and member technical filters.
    q.filters.search = None;
    q.filters.visual_theme = Some("UI".to_string());
    q.filters.design_scheme = Some("Nord".to_string());
    q.filters.format = Some("PNG".to_string());
    q.filters.min_long_edge = Some(40);
    let filtered = library_service::list_gallery_images(&state.db, &q).expect("filters");
    assert_eq!(filtered.total, 1);
    assert_eq!(filtered.items[0].id, set_id);

    q.filters.min_long_edge = Some(9999);
    let none = library_service::list_gallery_images(&state.db, &q).expect("filter none");
    assert_eq!(none.total, 0);

    // Tag filter uses set tags, and tag counts include sets.
    q = base_query(GalleryScope::All);
    let minimal = updated
        .tags
        .iter()
        .find(|tag| tag.name == "Minimal")
        .expect("minimal tag")
        .id
        .clone();
    q.filters.tag_id = Some(minimal.clone());
    let tagged = library_service::list_gallery_images(&state.db, &q).expect("tag filter");
    assert_eq!(tagged.total, 1);
    assert_eq!(tagged.items[0].id, set_id);
    let tag_counts = library_service::list_tags(&state.db).expect("tag counts");
    let minimal_count = tag_counts
        .iter()
        .find(|tag| tag.id == minimal)
        .expect("minimal count")
        .image_count;
    assert_eq!(minimal_count, 1);

    // Favorite is shared at set level.
    let favorite = set_service::set_image_set_favorite(&state.db, &set_id, true).expect("favorite");
    assert!(favorite.is_favorite);
    let favorites = library_service::list_gallery_images(
        &state.db,
        &base_query(GalleryScope::Favorites),
    )
    .expect("favorites");
    assert_eq!(favorites.total, 1);
    assert_eq!(favorites.items[0].id, set_id);

    // Move the whole set (and members) to the folder.
    let moved = set_service::move_image_set(&state.db, &set_id, &collection.id, Some(&folder.id))
        .expect("move set");
    assert_eq!(moved.collection_id, collection.id);
    assert_eq!(moved.folder_id.as_deref(), Some(folder.id.as_str()));
    for image_id in &image_ids {
        let image = state
            .db
            .with_conn(|conn| images::get(conn, image_id))
            .expect("member image");
        assert_eq!(image.collection_id, collection.id);
        assert_eq!(image.folder_id.as_deref(), Some(folder.id.as_str()));
    }
    let folder_view = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::Folder,
            collection_id: None,
            folder_id: Some(folder.id.clone()),
            filters: GalleryFilters::default(),
            sort: GallerySort::Recent,
            offset: 0,
            limit: 100,
        },
    )
    .expect("folder view");
    assert_eq!(folder_view.total, 1);
    assert_eq!(folder_view.items[0].id, set_id);

    // Change cover and reorder members.
    let cover = set_service::set_image_set_cover(&state.db, &set_id, &image_ids[2])
        .expect("set cover");
    assert_eq!(cover.cover_image_id, image_ids[2]);
    let reordered = set_service::reorder_image_set(
        &state.db,
        &set_id,
        &[image_ids[2].clone(), image_ids[0].clone(), image_ids[1].clone()],
    )
    .expect("reorder");
    let order: Vec<&str> = reordered.images.iter().map(|image| image.id.as_str()).collect();
    assert_eq!(
        order,
        vec![image_ids[2].as_str(), image_ids[0].as_str(), image_ids[1].as_str()]
    );
    assert!(matches!(
        set_service::reorder_image_set(&state.db, &set_id, &[image_ids[0].clone()]).unwrap_err(),
        AppError::InvalidInput(_)
    ));
    let card = state
        .db
        .with_conn(|conn| images::get_gallery(conn, &set_id))
        .expect("card");
    assert_eq!(card.cover_image_id, image_ids[2]);

    // Add images to an existing set.
    let (_add_src, add_paths) = make_sources("added", 2);
    let add_report =
        image_service::import_files_into_set(&state.db, state.storage.as_ref(), &set_id, &add_paths)
            .expect("add images");
    assert_eq!(add_report.imported, 2);
    assert_eq!(add_report.set_id.as_deref(), Some(set_id.as_str()));
    let after_add = set_service::get_image_set_details(&state.db, &set_id).expect("details");
    assert_eq!(after_add.images.len(), 5);
    let added_ids: Vec<String> = add_report
        .items
        .iter()
        .map(|item| item.image_id.clone().expect("added id"))
        .collect();
    assert_eq!(after_add.images[3].id, added_ids[0]);
    assert_eq!(after_add.images[4].id, added_ids[1]);

    // Removing one image from a 5-image set detaches it without deleting files
    // or disturbing the remaining set.
    let removed_id = image_ids[1].clone();
    let after_remove = set_service::remove_image_from_set(&state.db, &set_id, &removed_id)
        .expect("remove member")
        .expect("set still exists");
    assert_eq!(after_remove.images.len(), 4);
    assert!(after_remove.images.iter().all(|image| image.id != removed_id));
    let detached = state
        .db
        .with_conn(|conn| images::get(conn, &removed_id))
        .expect("detached image still exists");
    assert!(state.storage.key_exists(&detached.storage_key).expect("detached file exists"));
    assert!(state
        .storage
        .resolve_derivative(&removed_id, DerivativeKind::Thumbnail)
        .expect("resolve thumb")
        .is_some());
    let detached_card = state
        .db
        .with_conn(|conn| images::get_gallery(conn, &removed_id))
        .expect("detached card");
    assert_eq!(detached_card.kind, GalleryCardKind::Image);
    // All other members and files are untouched.
    for image_id in &image_ids {
        if image_id == &removed_id {
            continue;
        }
        let image = state
            .db
            .with_conn(|conn| images::get(conn, image_id))
            .expect("remaining image");
        assert!(state.storage.key_exists(&image.storage_key).expect("remaining file"));
    }
}

#[test]
fn removing_from_two_image_set_dissolves_and_inherits_shared_metadata() {
    let (_dir, state) = setup();
    let (_src, paths) = make_sources("pair", 2);
    let report = image_service::import_files_with_title(
        &state.db,
        state.storage.as_ref(),
        &paths,
        None,
        Some("Pair"),
    )
    .expect("import");
    let set_id = report.set_id.clone().expect("set id");
    let first = report.items[0].image_id.clone().expect("first");
    let second = report.items[1].image_id.clone().expect("second");

    set_service::update_image_set_details(
        &state.db,
        &set_id,
        &UpdateImageSetInput {
            title: Some("Pair Title".to_string()),
            description: Some("Pair Description".to_string()),
            visual_theme: Some("Warm".to_string()),
            design_scheme: Some("Retro".to_string()),
            tags: vec!["Shared".to_string()],
        },
    )
    .expect("update set");
    set_service::set_image_set_favorite(&state.db, &set_id, true).expect("favorite");

    // Removing the cover (first) leaves the second image as a single entry
    // inheriting shared set metadata; the removed first image stays plain.
    let result = set_service::remove_image_from_set(&state.db, &set_id, &first).expect("remove");
    assert!(result.is_none());
    assert!(matches!(
        state
            .db
            .with_conn(|conn| image_sets::get(conn, &set_id))
            .unwrap_err(),
        AppError::NotFound(_)
    ));

    let remaining = image_service::get_image_details(&state.db, &second).expect("remaining details");
    assert_eq!(remaining.title.as_deref(), Some("Pair Title"));
    assert_eq!(remaining.description.as_deref(), Some("Pair Description"));
    assert_eq!(remaining.visual_theme.as_deref(), Some("Warm"));
    assert_eq!(remaining.design_scheme.as_deref(), Some("Retro"));
    assert!(remaining.is_favorite);
    assert_eq!(remaining.tags.len(), 1);
    assert_eq!(remaining.tags[0].name, "Shared");

    let removed = image_service::get_image_details(&state.db, &first).expect("removed details");
    assert_eq!(removed.title, None);
    assert_eq!(removed.visual_theme, None);
    assert!(!removed.is_favorite);
    assert_eq!(removed.tags.len(), 0);

    // Both images remain in the library as separate single-image cards.
    let all = library_service::list_gallery_images(&state.db, &base_query(GalleryScope::All))
        .expect("gallery");
    assert_eq!(all.total, 2);
    assert!(all.items.iter().all(|item| item.kind == GalleryCardKind::Image));
    assert!(id_set(&all).contains(&first));
    assert!(id_set(&all).contains(&second));
}

#[test]
fn deleting_set_removes_all_member_records_and_files_safely() {
    let (root_dir, state) = setup();
    let (_src, paths) = make_sources("del", 3);
    let report = image_service::import_files_with_title(
        &state.db,
        state.storage.as_ref(),
        &paths,
        None,
        Some("Delete Me"),
    )
    .expect("import");
    let set_id = report.set_id.clone().expect("set id");
    let image_ids: Vec<String> = report
        .items
        .iter()
        .map(|item| item.image_id.clone().expect("image id"))
        .collect();

    // Simulate a DB failure partway through deletion: files and rows restore.
    state
        .db
        .with_conn(|conn| {
            conn.execute_batch(
                "CREATE TRIGGER fail_set_image_delete BEFORE DELETE ON images
                 BEGIN
                     SELECT RAISE(ABORT, 'simulated set delete failure');
                 END;",
            )?;
            Ok(())
        })
        .expect("create trigger");
    let err = set_service::delete_image_set(&state.db, state.storage.as_ref(), &set_id).unwrap_err();
    assert!(err.to_string().contains("simulated set delete failure"));
    assert!(state
        .db
        .with_conn(|conn| image_sets::get(conn, &set_id))
        .is_ok());
    for image_id in &image_ids {
        assert!(state
            .db
            .with_conn(|conn| images::get(conn, image_id))
            .is_ok());
    }
    assert_eq!(count_files(&root_dir.path().join("library/images")), 3);
    assert_eq!(count_files(&root_dir.path().join("thumbnails")), 3);
    assert_eq!(count_files(&root_dir.path().join("previews")), 3);
    let leftover_delete_tmp = fs::read_dir(state.storage.tmp_dir())
        .expect("tmp dir")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("delete-"))
        .count();
    assert_eq!(leftover_delete_tmp, 0, "staged deletions restored/cleaned");

    state
        .db
        .with_conn(|conn| {
            conn.execute_batch("DROP TRIGGER fail_set_image_delete;")?;
            Ok(())
        })
        .expect("drop trigger");

    set_service::delete_image_set(&state.db, state.storage.as_ref(), &set_id).expect("delete set");
    assert!(matches!(
        state
            .db
            .with_conn(|conn| image_sets::get(conn, &set_id))
            .unwrap_err(),
        AppError::NotFound(_)
    ));
    for image_id in &image_ids {
        assert!(matches!(
            state
                .db
                .with_conn(|conn| images::get(conn, image_id))
                .unwrap_err(),
            AppError::NotFound(_)
        ));
    }
    assert_eq!(count_files(&root_dir.path().join("library/images")), 0);
    assert_eq!(count_files(&root_dir.path().join("thumbnails")), 0);
    assert_eq!(count_files(&root_dir.path().join("previews")), 0);
    let leftover_delete_tmp = fs::read_dir(state.storage.tmp_dir())
        .expect("tmp dir")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("delete-"))
        .count();
    assert_eq!(leftover_delete_tmp, 0);
}

#[test]
fn migration_v2_to_v3_preserves_existing_single_image_data() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("omamuse.db");
    {
        let conn = rusqlite::Connection::open(&db_path).expect("open legacy db");
        conn.execute_batch("PRAGMA foreign_keys = ON;").expect("foreign keys");
        for migration in ["0001_initial_schema.sql", "0002_performance_indexes.sql"] {
            let sql = fs::read_to_string(
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("src/database/migrations")
                    .join(migration),
            )
            .expect("read migration");
            conn.execute_batch(&sql).expect("apply migration");
        }
        conn.pragma_update(None, "user_version", 2).expect("version 2");
        conn.execute(
            "INSERT INTO collections (id, name, description, sort_order, created_at, updated_at)
             VALUES ('col-1', 'Existing', NULL, 0,
                     '2024-01-01T00:00:00.000Z', '2024-01-01T00:00:00.000Z')",
            [],
        )
        .expect("collection");
        conn.execute(
            "INSERT INTO images (id, collection_id, folder_id, filename, title, description,
                                 storage_key, content_hash, mime_type, format, file_size,
                                 width, height, is_favorite, created_at, updated_at)
             VALUES ('img-1', 'col-1', NULL, 'old.png', 'Old title', NULL,
                     'images/img-1.png', 'hash', 'image/png', 'PNG', 1234, 100, 50, 1,
                     '2024-01-01T00:00:00.000Z', '2024-01-02T00:00:00.000Z')",
            [],
        )
        .expect("image");
    }

    let db = Database::open(&db_path).expect("open and migrate");
    assert_eq!(db.schema_version().expect("version"), migrations::LATEST_VERSION);
    db.with_conn(|conn| {
        let image = images::get(conn, "img-1")?;
        assert_eq!(image.title.as_deref(), Some("Old title"));
        assert!(image.is_favorite);
        assert_eq!(image.width, 100);
        let set_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM image_sets", [], |row| row.get(0))?;
        let member_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM image_set_members", [], |row| row.get(0))?;
        assert_eq!(set_count, 0);
        assert_eq!(member_count, 0);
        let card = images::get_gallery(conn, "img-1")?;
        assert_eq!(card.kind, GalleryCardKind::Image);
        assert_eq!(card.image_count, 1);
        Ok(())
    })
    .expect("verify migrated data");

    let backups: Vec<PathBuf> = fs::read_dir(dir.path())
        .expect("read dir")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with("omamuse.backup-v2-") && name.ends_with(".db"))
                .unwrap_or(false)
        })
        .collect();
    assert_eq!(backups.len(), 1, "expected pre-upgrade v2 backup");
}

#[test]
fn deleting_member_image_directly_is_refused_and_leaves_set_intact() {
    let (_dir, state) = setup();
    let (_src, paths) = make_sources("guard", 2);
    let report = image_service::import_files_with_title(
        &state.db,
        state.storage.as_ref(),
        &paths,
        None,
        None,
    )
    .expect("import");
    let set_id = report.set_id.clone().expect("set id");
    let first = report.items[0].image_id.clone().expect("first");
    assert!(matches!(
        image_service::delete_image(&state.db, state.storage.as_ref(), &first).unwrap_err(),
        AppError::Conflict(_)
    ));
    assert!(matches!(
        library_service::set_image_favorite(&state.db, &first, true).unwrap_err(),
        AppError::Conflict(_)
    ));
    assert!(matches!(
        image_service::update_image_details(
            &state.db,
            &first,
            &omamuse_lib::models::UpdateImageDetailsInput {
                title: Some("x".to_string()),
                description: None,
                visual_theme: None,
                design_scheme: None,
                tags: Vec::new(),
            },
        )
        .unwrap_err(),
        AppError::Conflict(_)
    ));
    let details = set_service::get_image_set_details(&state.db, &set_id).expect("set intact");
    assert_eq!(details.images.len(), 2);
}

#[test]
fn folder_deletion_preserves_sets_and_collection_deletion_refuses_nonempty_set() {
    let (_dir, state) = setup();
    let collection = library_service::create_collection(&state.db, "Sets").expect("collection");
    let folder = library_service::create_folder(&state.db, &collection.id, None, "Group")
        .expect("folder");
    let (_src, paths) = make_sources("folder", 2);
    let report = image_service::import_files_with_title(
        &state.db,
        state.storage.as_ref(),
        &paths,
        Some(&collection.id),
        Some("Folder Set"),
    )
    .expect("import");
    let set_id = report.set_id.clone().expect("set id");
    set_service::move_image_set(&state.db, &set_id, &collection.id, Some(&folder.id))
        .expect("move set");

    // A collection containing a set (and its images) cannot be deleted.
    assert!(matches!(
        library_service::delete_collection(&state.db, &collection.id).unwrap_err(),
        AppError::Conflict(_)
    ));

    // Deleting the folder moves the set and its images to the collection root
    // without deleting any images or files.
    library_service::delete_folder(&state.db, &folder.id).expect("delete folder");
    let details = set_service::get_image_set_details(&state.db, &set_id).expect("set survives");
    assert_eq!(details.folder_id, None);
    assert_eq!(details.images.len(), 2);
    for image in &details.images {
        let stored = state
            .db
            .with_conn(|conn| images::get(conn, &image.id))
            .expect("image survives");
        assert_eq!(stored.folder_id, None);
    }
    let card = state
        .db
        .with_conn(|conn| images::get_gallery(conn, &set_id))
        .expect("card");
    assert_eq!(card.kind, GalleryCardKind::Set);
    assert_eq!(card.folder_id, None);
}
