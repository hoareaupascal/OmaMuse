use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use rusqlite::{params, Connection};
use tempfile::tempdir;
use uuid::Uuid;

use omamuse_lib::database::repositories::{images, metadata, tags};
use omamuse_lib::database::{migrations, Database};
use omamuse_lib::models::{
    GalleryFilters, GalleryQuery, GalleryScope, GallerySort, ImageMetadataInput, NewImage, Tone,
};
use omamuse_lib::services::library_service;
use omamuse_lib::state::AppState;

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

#[test]
fn legacy_v1_database_migrates_to_latest_with_backup_and_preserves_data() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("omamuse.db");
    {
        let conn = Connection::open(&db_path).expect("open legacy db");
        conn.execute_batch("PRAGMA foreign_keys = ON;").expect("foreign keys");
        let migration_sql = fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("src/database/migrations/0001_initial_schema.sql"),
        )
        .expect("read migration 1");
        conn.execute_batch(&migration_sql).expect("apply migration 1");
        conn.pragma_update(None, "user_version", 1).expect("set user_version 1");
        conn.execute(
            "INSERT INTO collections (id, name, description, sort_order, created_at, updated_at)
             VALUES ('legacy-collection', 'Legacy', NULL, 0,
                     '2024-01-01T00:00:00.000Z', '2024-01-01T00:00:00.000Z')",
            [],
        )
        .expect("insert legacy row");
    }

    let db = Database::open(&db_path).expect("open and migrate");
    assert_eq!(db.schema_version().expect("version"), migrations::LATEST_VERSION);

    let backups: Vec<PathBuf> = fs::read_dir(dir.path())
        .expect("read dir")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with("omamuse.backup-v1-") && name.ends_with(".db"))
                .unwrap_or(false)
        })
        .collect();
    assert_eq!(backups.len(), 1, "expected pre-upgrade backup");
    let backup = Connection::open(&backups[0]).expect("open backup");
    let backup_version: i64 = backup
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("backup version");
    assert_eq!(backup_version, 1);
    let legacy_name: String = backup
        .query_row(
            "SELECT name FROM collections WHERE id = 'legacy-collection'",
            [],
            |row| row.get(0),
        )
        .expect("backup data");
    assert_eq!(legacy_name, "Legacy");

    db.with_conn(|conn| {
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM collections WHERE id = 'legacy-collection'",
            [],
            |row| row.get(0),
        )?;
        assert_eq!(count, 1, "legacy data preserved after migration");
        for index in [
            "idx_images_updated_at",
            "idx_images_file_size",
            "idx_collections_sort_order",
            "idx_folders_sort_order",
        ] {
            let exists: i64 = conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = ?1",
                params![index],
                |row| row.get(0),
            )?;
            assert_eq!(exists, 1, "missing performance index {index}");
        }
        Ok(())
    })
    .expect("verify migrated database");
}

#[test]
fn startup_cleans_stale_temp_files_without_touching_library() {
    let dir = tempdir().expect("tempdir");
    let state = AppState::initialize(dir.path()).expect("initialize");
    let tmp_dir = state.storage.tmp_dir();
    fs::write(tmp_dir.join("stale.staged"), b"incomplete import").expect("write stale staged");
    fs::write(tmp_dir.join("delete-stale.png"), b"interrupted delete").expect("write stale delete");
    drop(state);

    let state = AppState::initialize(dir.path()).expect("reinitialize");
    let remaining = fs::read_dir(state.storage.tmp_dir())
        .expect("read tmp")
        .count();
    assert_eq!(remaining, 0);
    assert_eq!(state.db.schema_version().expect("version"), migrations::LATEST_VERSION);
    assert!(dir.path().join("database/omamuse.db").is_file());
}

#[test]
fn large_library_search_filter_sort_and_pagination_stay_correct_and_bounded() {
    let dir = tempdir().expect("tempdir");
    let state = AppState::initialize(dir.path()).expect("initialize");
    let collection = library_service::create_collection(&state.db, "Large").expect("collection");
    let folder = library_service::create_folder(&state.db, &collection.id, None, "Folder")
        .expect("folder");

    let (common_tag, group_tags) = state
        .db
        .with_conn(|conn| {
            let common = tags::create(conn, "Common")?;
            let mut groups = Vec::new();
            for index in 0..10 {
                groups.push(tags::create(conn, &format!("Group {index}"))?);
            }
            Ok((common, groups))
        })
        .expect("create tags");

    const COUNT: usize = 1000;
    let formats = [("PNG", "image/png", "png"), ("JPEG", "image/jpeg", "jpg"), ("WEBP", "image/webp", "webp"), ("GIF", "image/gif", "gif")];
    let colors = ["#0e1720", "#f59e0b", "#84cc16", "#e2e8f0"];
    let themes = ["UI", "Nature", "Motion"];
    let schemes = ["Nord", "Warm", "Retro"];

    let seed_start = Instant::now();
    state
        .db
        .with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            for index in 0..COUNT {
                let id = Uuid::new_v4().to_string();
                let (format, mime, extension) = formats[index % formats.len()];
                let width = 800 + ((index % 5) as i64) * 400;
                let height = 600 + ((index % 3) as i64) * 300;
                let file_size = 10_000 + (index as i64) * 1_000;
                let input = NewImage {
                    collection_id: collection.id.clone(),
                    folder_id: if index % 2 == 0 {
                        Some(folder.id.clone())
                    } else {
                        None
                    },
                    filename: format!("img-{index:04}.{extension}"),
                    title: Some(if index % 100 == 0 {
                        format!("Special Image {index}")
                    } else {
                        format!("Image {index}")
                    }),
                    description: Some(if index % 50 == 0 {
                        "Highlighted description".to_string()
                    } else {
                        format!("Description {index}")
                    }),
                    storage_key: format!("images/{id}.{extension}"),
                    content_hash: format!("{:0>64}", format!("h{index}")),
                    mime_type: mime.to_string(),
                    format: format.to_string(),
                    file_size,
                    width,
                    height,
                };
                images::create_with_id(&tx, &id, &input)?;
                metadata::create(
                    &tx,
                    &id,
                    &ImageMetadataInput {
                        tone: match index % 3 {
                            0 => Tone::Dark,
                            1 => Tone::Light,
                            _ => Tone::Mixed,
                        },
                        dominant_color: Some(colors[index % colors.len()].to_string()),
                        visual_theme: Some(themes[index % themes.len()].to_string()),
                        design_scheme: Some(schemes[index % schemes.len()].to_string()),
                        exif_json: None,
                    },
                )?;
                if index % 10 == 0 {
                    tags::attach(&tx, &id, &common_tag.id)?;
                }
                tags::attach(&tx, &id, &group_tags[index % 10].id)?;
                let created = format!(
                    "2024-01-01T{:02}:{:02}:{:02}.000Z",
                    (index / 3600) % 24,
                    (index / 60) % 60,
                    index % 60
                );
                let updated = format!(
                    "2024-02-01T{:02}:{:02}:{:02}.000Z",
                    (index / 3600) % 24,
                    (index / 60) % 60,
                    index % 60
                );
                tx.execute(
                    "UPDATE images SET created_at = ?1, updated_at = ?2, is_favorite = ?3 WHERE id = ?4",
                    params![created, updated, if index % 7 == 0 { 1 } else { 0 }, id],
                )?;
            }
            tx.commit()?;
            Ok(())
        })
        .expect("seed large library");
    let seed_elapsed = seed_start.elapsed();
    assert!(
        seed_elapsed < Duration::from_secs(20),
        "seeding 1000 fixture images took too long: {seed_elapsed:?}"
    );

    let query_start = Instant::now();

    let mut q = base_query(GalleryScope::All);
    q.limit = 60;
    let first_page = library_service::list_gallery_images(&state.db, &q).expect("page 1");
    assert_eq!(first_page.total, COUNT as i64);
    assert_eq!(first_page.items.len(), 60);
    assert_eq!(first_page.items[0].filename, "img-0999.gif");
    q.offset = 960;
    let last_page = library_service::list_gallery_images(&state.db, &q).expect("last page");
    assert_eq!(last_page.items.len(), 40);
    assert_eq!(last_page.total, COUNT as i64);

    // Search across title/description/tags.
    q = base_query(GalleryScope::All);
    q.filters.search = Some("special".to_string());
    let special = library_service::list_gallery_images(&state.db, &q).expect("search title");
    assert_eq!(special.total, 10);
    q.filters.search = Some("highlighted".to_string());
    let highlighted =
        library_service::list_gallery_images(&state.db, &q).expect("search description");
    assert_eq!(highlighted.total, 20);
    q.filters.search = Some("Common".to_string());
    let common = library_service::list_gallery_images(&state.db, &q).expect("search tag");
    assert_eq!(common.total, 100);
    q.filters.search = None;

    // Combined filters.
    q.filters.tone = Some("dark".to_string());
    let dark = library_service::list_gallery_images(&state.db, &q).expect("tone filter");
    assert_eq!(dark.total, 334);
    q.filters.format = Some("PNG".to_string());
    let dark_png = library_service::list_gallery_images(&state.db, &q).expect("combined filter");
    assert_eq!(dark_png.total, 84); // indices divisible by 12 in 0..999
    q.filters.format = None;
    q.filters.tone = None;
    q.filters.tag_id = Some(common_tag.id.clone());
    let common_filtered =
        library_service::list_gallery_images(&state.db, &q).expect("tag filter");
    assert_eq!(common_filtered.total, 100);
    q.filters.tag_id = None;
    q.filters.min_long_edge = Some(2400);
    let huge = library_service::list_gallery_images(&state.db, &q).expect("resolution filter");
    assert_eq!(huge.total, 200); // width == 2400 when index % 5 == 4

    // Favorites scope.
    let mut favorites = base_query(GalleryScope::Favorites);
    favorites.limit = 200;
    let favorite_page =
        library_service::list_gallery_images(&state.db, &favorites).expect("favorites");
    assert_eq!(favorite_page.total, 143);

    // Sorting orders.
    q = base_query(GalleryScope::All);
    q.limit = 200;
    q.sort = GallerySort::Filename;
    let by_name = library_service::list_gallery_images(&state.db, &q).expect("sort filename");
    assert_eq!(by_name.items[0].filename, "img-0000.png");
    assert_eq!(by_name.items[1].filename, "img-0001.jpg");
    assert!(by_name
        .items
        .windows(2)
        .all(|pair| pair[0].filename <= pair[1].filename));

    q.sort = GallerySort::Size;
    let by_size = library_service::list_gallery_images(&state.db, &q).expect("sort size");
    assert_eq!(
        by_size.items.iter().take(4).map(|item| item.filename.as_str()).collect::<Vec<_>>(),
        vec!["img-0999.gif", "img-0998.webp", "img-0997.jpg", "img-0996.png"]
    );

    q.sort = GallerySort::Dimensions;
    let by_dimensions =
        library_service::list_gallery_images(&state.db, &q).expect("sort dimensions");
    let areas: Vec<i64> = by_dimensions
        .items
        .iter()
        .map(|item| item.width * item.height)
        .collect();
    assert!(areas.windows(2).all(|pair| pair[0] >= pair[1]));

    q.sort = GallerySort::Modified;
    let by_modified = library_service::list_gallery_images(&state.db, &q).expect("sort modified");
    assert_eq!(by_modified.items[0].filename, "img-0999.gif");
    assert_eq!(by_modified.items[1].filename, "img-0998.webp");

    q.sort = GallerySort::Recent;
    let by_recent = library_service::list_gallery_images(&state.db, &q).expect("sort recent");
    assert_eq!(by_recent.items[0].filename, "img-0999.gif");
    assert_eq!(by_recent.items[1].filename, "img-0998.webp");
    let query_elapsed = query_start.elapsed();
    assert!(
        query_elapsed < Duration::from_secs(5),
        "query suite took too long: {query_elapsed:?}"
    );
    eprintln!(
        "large-library timing: seed={seed_elapsed:?}, queries={query_elapsed:?}"
    );
}
