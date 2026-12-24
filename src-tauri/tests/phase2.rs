use std::fs;

use omamuse_lib::database::repositories::{collections, folders, images, metadata, palettes, settings, tags};
use omamuse_lib::database::{migrations, Database};
use omamuse_lib::error::AppError;
use omamuse_lib::models::{
    ImageMetadataInput, NewImage, Tone,
};
use omamuse_lib::state::AppState;
use omamuse_lib::storage::{DerivativeKind, LocalStorageProvider, StorageProvider};
use tempfile::tempdir;
use uuid::Uuid;

fn image_input(collection_id: &str, folder_id: Option<&str>, content_hash: &str) -> NewImage {
    NewImage {
        collection_id: collection_id.to_string(),
        folder_id: folder_id.map(str::to_string),
        filename: "example.png".to_string(),
        title: Some("Example".to_string()),
        description: None,
        storage_key: format!("images/{}.png", Uuid::new_v4()),
        content_hash: content_hash.to_string(),
        mime_type: "image/png".to_string(),
        format: "PNG".to_string(),
        file_size: 1234,
        width: 1920,
        height: 1080,
    }
}

#[test]
fn database_initializes_schema_and_enforces_foreign_keys() {
    let db = Database::open_in_memory().expect("open in-memory database");
    assert_eq!(db.schema_version().expect("schema version"), migrations::LATEST_VERSION);

    db.with_conn(|conn| {
        for table in [
            "collections",
            "folders",
            "images",
            "tags",
            "image_tags",
            "image_metadata",
            "color_palettes",
            "app_settings",
        ] {
            let exists: i64 = conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            )?;
            assert_eq!(exists, 1, "missing table {table}");
        }

        let foreign_keys: i64 = conn.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
        assert_eq!(foreign_keys, 1);

        // Applying migrations again is a no-op.
        migrations::migrate(conn, None)?;
        Ok(())
    })
    .expect("schema checks");

    assert_eq!(db.schema_version().expect("schema version"), migrations::LATEST_VERSION);
}

#[test]
fn collections_crud_and_delete_restriction() {
    let db = Database::open_in_memory().expect("open database");

    db.with_conn(|conn| {
        let first = collections::create(conn, "  UI / UX  ", Some("  interface  "))?;
        assert_eq!(first.name, "UI / UX");
        assert_eq!(first.description.as_deref(), Some("interface"));
        assert_eq!(first.sort_order, 0);
        assert!(first.created_at.ends_with('Z'));
        assert_eq!(first.created_at.len(), 24, "UTC ISO-8601 ms timestamp");
        assert!(first.created_at.contains('T'));

        let second = collections::create(conn, "Architecture", None)?;
        assert_eq!(second.sort_order, 1);

        let list = collections::list(conn)?;
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, first.id);

        let updated = collections::update(conn, &first.id, "UI Design", Some("updated"))?;
        assert_eq!(updated.name, "UI Design");
        assert_eq!(updated.description.as_deref(), Some("updated"));

        let sorted = collections::set_sort_order(conn, &first.id, 5)?;
        assert_eq!(sorted.sort_order, 5);
        let list = collections::list(conn)?;
        assert_eq!(list[0].id, second.id);

        assert!(matches!(
            collections::create(conn, "   ", None).unwrap_err(),
            AppError::InvalidInput(_)
        ));

        // A collection with a folder cannot be silently deleted.
        let folder = folders::create(conn, &second.id, None, "Room")?;
        let blocked = collections::delete(conn, &second.id).unwrap_err();
        assert!(matches!(blocked, AppError::Conflict(_)), "got {blocked:?}");

        folders::delete(conn, &folder.id)?;
        collections::delete(conn, &second.id)?;
        assert!(matches!(
            collections::get(conn, &second.id).unwrap_err(),
            AppError::NotFound(_)
        ));

        Ok(())
    })
    .expect("collection repository");
}

#[test]
fn folders_enforce_same_collection_reject_cycles_and_delete_safely() {
    let db = Database::open_in_memory().expect("open database");

    db.with_conn(|conn| {
        let col_a = collections::create(conn, "A", None)?;
        let col_b = collections::create(conn, "B", None)?;

        let root = folders::create(conn, &col_a.id, None, "Root")?;
        let child = folders::create(conn, &col_a.id, Some(&root.id), "Child")?;
        let grand = folders::create(conn, &col_a.id, Some(&child.id), "Grand")?;
        let other = folders::create(conn, &col_b.id, None, "Other")?;
        assert_eq!(root.sort_order, 0);
        assert_eq!(child.sort_order, 0);

        // Parent must be in the same collection.
        assert!(matches!(
            folders::create(conn, &col_a.id, Some(&other.id), "Nope").unwrap_err(),
            AppError::InvalidInput(_)
        ));
        assert!(matches!(
            folders::move_folder(conn, &root.id, Some(&root.id)).unwrap_err(),
            AppError::InvalidInput(_)
        ));
        assert!(matches!(
            folders::move_folder(conn, &root.id, Some(&grand.id)).unwrap_err(),
            AppError::InvalidInput(_)
        ));

        let moved = folders::move_folder(conn, &grand.id, Some(&root.id))?;
        assert_eq!(moved.parent_id.as_deref(), Some(root.id.as_str()));

        let img_child = images::create(conn, &image_input(&col_a.id, Some(&child.id), &"1".repeat(64)))?;
        let img_root = images::create(conn, &image_input(&col_a.id, None, &"2".repeat(64)))?;
        assert_eq!(img_child.folder_id.as_deref(), Some(child.id.as_str()));

        // Deleting a folder moves its images to the collection root and
        // reparents child folders; images are never deleted.
        let summary = folders::delete(conn, &child.id)?;
        assert_eq!(summary.moved_images, 1);
        assert_eq!(summary.reparented_folders, 0);
        let moved_img = images::get(conn, &img_child.id)?;
        assert_eq!(moved_img.folder_id, None);
        assert_eq!(moved_img.collection_id, col_a.id);
        assert!(images::get(conn, &img_root.id).is_ok());

        let summary = folders::delete(conn, &root.id)?;
        assert_eq!(summary.moved_images, 0);
        assert_eq!(summary.reparented_folders, 1);
        let reparented = folders::get(conn, &grand.id)?;
        assert_eq!(reparented.parent_id, None);

        let renamed = folders::update_name(conn, &grand.id, "Grand renamed")?;
        assert_eq!(renamed.name, "Grand renamed");

        let list = folders::list_by_collection(conn, &col_a.id)?;
        assert!(list.iter().any(|folder| folder.id == grand.id));
        assert!(!list.iter().any(|folder| folder.id == child.id));

        Ok(())
    })
    .expect("folder repository");
}

#[test]
fn images_crud_relations_and_cascade_delete() {
    let db = Database::open_in_memory().expect("open database");

    db.with_conn(|conn| {
        let col_a = collections::create(conn, "A", None)?;
        let col_b = collections::create(conn, "B", None)?;
        let folder_a = folders::create(conn, &col_a.id, None, "F")?;
        let folder_b = folders::create(conn, &col_b.id, None, "G")?;

        let hash = "a".repeat(64);
        let image = images::create(conn, &image_input(&col_a.id, Some(&folder_a.id), &hash))?;
        assert!(Uuid::parse_str(&image.id).is_ok());
        assert!((image.aspect_ratio - 16.0 / 9.0).abs() < 1e-9);
        assert!(!image.is_favorite);
        assert_eq!(image.width, 1920);
        assert_eq!(image.height, 1080);

        let updated = images::update_details(conn, &image.id, Some("New title"), Some("desc"))?;
        assert_eq!(updated.title.as_deref(), Some("New title"));
        assert_eq!(updated.description.as_deref(), Some("desc"));

        let favorite = images::set_favorite(conn, &image.id, true)?;
        assert!(favorite.is_favorite);
        let unfavorite = images::set_favorite(conn, &image.id, false)?;
        assert!(!unfavorite.is_favorite);

        let found = images::find_by_content_hash(conn, &hash)?
            .expect("find image by content hash");
        assert_eq!(found.id, image.id);
        assert!(images::list_by_collection(conn, &col_a.id)?.iter().any(|i| i.id == image.id));
        assert_eq!(images::list_all(conn)?.len(), 1);

        // Folder must belong to the image's collection.
        assert!(matches!(
            images::set_folder(conn, &image.id, Some(&folder_b.id)).unwrap_err(),
            AppError::InvalidInput(_)
        ));
        let inserted_bad = images::create(
            conn,
            &image_input(&col_a.id, Some(&folder_b.id), &"b".repeat(64)),
        );
        assert!(matches!(inserted_bad.unwrap_err(), AppError::Conflict(_)));

        let meta = metadata::create(
            conn,
            &image.id,
            &ImageMetadataInput {
                tone: Tone::Dark,
                dominant_color: Some("#AABBCC".to_string()),
                visual_theme: Some("Minimal".to_string()),
                design_scheme: Some("Nord".to_string()),
                exif_json: None,
            },
        )?;
        assert_eq!(meta.dominant_color.as_deref(), Some("#aabbcc"));

        let palette = palettes::replace(
            conn,
            &image.id,
            &["#AABBCC".to_string(), "#112233".to_string()],
        )?;
        assert_eq!(palette.len(), 2);
        assert_eq!(palette[0].hex_color, "#aabbcc");

        let tag = tags::create(conn, "Dark")?;
        assert!(tags::attach(conn, &image.id, &tag.id)?);

        // Deleting the image cascades metadata, palette and tag links; the tag
        // itself and its associations with other images survive.
        let deleted = images::delete(conn, &image.id)?;
        assert_eq!(deleted.storage_key, image.storage_key);
        assert!(matches!(images::get(conn, &image.id).unwrap_err(), AppError::NotFound(_)));
        assert!(matches!(metadata::get(conn, &image.id).unwrap_err(), AppError::NotFound(_)));
        assert!(palettes::get(conn, &image.id)?.is_empty());
        assert!(tags::list_for_image(conn, &image.id)?.is_empty());
        assert!(tags::get(conn, &tag.id).is_ok());

        Ok(())
    })
    .expect("image repository");
}

#[test]
fn tags_are_case_insensitive_unique_and_links_cascade() {
    let db = Database::open_in_memory().expect("open database");

    db.with_conn(|conn| {
        let collection = collections::create(conn, "Collection", None)?;
        let image_one = images::create(conn, &image_input(&collection.id, None, &"c".repeat(64)))?;
        let image_two = images::create(conn, &image_input(&collection.id, None, &"d".repeat(64)))?;

        let tag = tags::create(conn, "  Minimalist  ")?;
        assert_eq!(tag.name, "Minimalist");
        assert_eq!(tag.name_normalized, "minimalist");
        assert!(tags::find_by_name(conn, "MINIMALIST")?.is_some());
        assert!(matches!(
            tags::create(conn, "minimalist").unwrap_err(),
            AppError::Conflict(_)
        ));

        let unicode = tags::create(conn, "Été")?;
        assert_eq!(unicode.name_normalized, "été");
        assert!(matches!(
            tags::create(conn, "été").unwrap_err(),
            AppError::Conflict(_)
        ));

        let renamed = tags::rename(conn, &unicode.id, "Summer")?;
        assert_eq!(renamed.name, "Summer");
        assert_eq!(renamed.name_normalized, "summer");

        assert!(tags::attach(conn, &image_one.id, &tag.id)?);
        assert!(!tags::attach(conn, &image_one.id, &tag.id)?);
        assert_eq!(tags::list_for_image(conn, &image_one.id)?.len(), 1);

        let replaced = tags::set_for_image(
            conn,
            &image_one.id,
            &[tag.id.clone(), unicode.id.clone(), tag.id.clone()],
        )?;
        assert_eq!(replaced.len(), 2);

        assert!(tags::detach(conn, &image_one.id, &tag.id)?);
        assert!(!tags::detach(conn, &image_one.id, &tag.id)?);
        assert!(tags::attach(conn, &image_two.id, &tag.id)?);

        tags::delete(conn, &tag.id)?;
        assert!(matches!(tags::get(conn, &tag.id).unwrap_err(), AppError::NotFound(_)));
        assert!(tags::list_for_image(conn, &image_two.id)?.is_empty());
        assert!(images::get(conn, &image_one.id).is_ok());
        assert!(images::get(conn, &image_two.id).is_ok());

        // Replacing with an unknown tag fails and rolls back previous links.
        let before = tags::list_for_image(conn, &image_one.id)?;
        assert!(tags::set_for_image(
            conn,
            &image_one.id,
            &[unicode.id.clone(), "missing-tag".to_string()],
        )
        .is_err());
        assert_eq!(tags::list_for_image(conn, &image_one.id)?, before);

        let all = tags::list(conn)?;
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, unicode.id);

        Ok(())
    })
    .expect("tag repository");
}

#[test]
fn metadata_and_palette_validate_and_replace() {
    let db = Database::open_in_memory().expect("open database");

    db.with_conn(|conn| {
        let collection = collections::create(conn, "Collection", None)?;
        let image = images::create(conn, &image_input(&collection.id, None, &"e".repeat(64)))?;

        let input = ImageMetadataInput {
            tone: Tone::Light,
            dominant_color: Some(" #A1B2C3 ".to_string()),
            visual_theme: None,
            design_scheme: None,
            exif_json: Some("{\"Make\":\"Test\"}".to_string()),
        };
        let meta = metadata::create(conn, &image.id, &input)?;
        assert_eq!(meta.tone, Tone::Light);
        assert_eq!(meta.dominant_color.as_deref(), Some("#a1b2c3"));
        assert!(matches!(
            metadata::create(conn, &image.id, &input).unwrap_err(),
            AppError::Conflict(_)
        ));

        let user_fields = metadata::set_user_fields(conn, &image.id, Some(" Warm "), Some("Nord"))?;
        assert_eq!(user_fields.visual_theme.as_deref(), Some("Warm"));
        assert_eq!(user_fields.design_scheme.as_deref(), Some("Nord"));
        assert_eq!(user_fields.tone, Tone::Light);

        let updated = metadata::update(
            conn,
            &image.id,
            &ImageMetadataInput {
                tone: Tone::Mixed,
                dominant_color: None,
                visual_theme: Some("Warm".to_string()),
                design_scheme: Some("Nord".to_string()),
                exif_json: None,
            },
        )?;
        assert_eq!(updated.tone, Tone::Mixed);
        assert_eq!(updated.dominant_color, None);

        assert!(metadata::update(
            conn,
            &image.id,
            &ImageMetadataInput {
                tone: Tone::Unknown,
                dominant_color: Some("not-a-color".to_string()),
                visual_theme: None,
                design_scheme: None,
                exif_json: None,
            },
        )
        .is_err());

        let colors: Vec<String> = (0..16)
            .map(|index| format!("#{:02x}{:02x}{:02x}", index * 16, index * 8, index))
            .collect();
        let stored = palettes::replace(conn, &image.id, &colors)?;
        assert_eq!(stored.len(), 16);
        assert_eq!(stored[0].position, 0);
        assert_eq!(stored[15].position, 15);

        let replaced = palettes::replace(
            conn,
            &image.id,
            &["#FFFFFF".to_string(), "#000000".to_string()],
        )?;
        assert_eq!(replaced.len(), 2);
        assert_eq!(palettes::get(conn, &image.id)?.len(), 2);

        let too_many = vec!["#000000".to_string(); 17];
        assert!(matches!(
            palettes::replace(conn, &image.id, &too_many).unwrap_err(),
            AppError::InvalidInput(_)
        ));
        assert!(matches!(
            palettes::replace(conn, &image.id, &["nope".to_string()]).unwrap_err(),
            AppError::InvalidInput(_)
        ));
        assert!(matches!(
            palettes::replace(conn, "missing-image", &["#000000".to_string()]).unwrap_err(),
            AppError::NotFound(_)
        ));

        assert_eq!("Dark".parse::<Tone>().expect("tone"), Tone::Dark);
        assert!("nope".parse::<Tone>().is_err());

        Ok(())
    })
    .expect("metadata and palette repositories");
}

#[test]
fn settings_upsert_list_and_delete() {
    let db = Database::open_in_memory().expect("open database");

    db.with_conn(|conn| {
        assert!(settings::get(conn, "sidebar_width")?.is_none());

        let created = settings::set(conn, " sidebar_width ", "260")?;
        assert_eq!(created.key, "sidebar_width");
        assert_eq!(created.value, "260");

        let updated = settings::set(conn, "sidebar_width", "280")?;
        assert_eq!(updated.value, "280");
        settings::set(conn, "sort_order", "recent")?;

        let list = settings::list(conn)?;
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].key, "sidebar_width");

        assert!(matches!(
            settings::set(conn, "   ", "x").unwrap_err(),
            AppError::InvalidInput(_)
        ));

        assert!(settings::delete(conn, "sidebar_width")?);
        assert!(!settings::delete(conn, "sidebar_width")?);
        assert!(settings::get(conn, "sidebar_width")?.is_none());

        Ok(())
    })
    .expect("settings repository");
}

#[test]
fn app_state_initializes_layout_and_persists_across_restart() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();

    {
        let state = AppState::initialize(root).expect("initialize app state");
        assert!(root.join("database/omamuse.db").is_file());
        for path in ["library/images", "thumbnails", "previews", "cache", "tmp"] {
            assert!(root.join(path).is_dir(), "missing {path}");
        }
        assert_eq!(state.db.schema_version().expect("version"), migrations::LATEST_VERSION);

        state
            .db
            .with_conn(|conn| {
                let collection = collections::create(conn, "Persisted", Some("desc"))?;
                images::create(conn, &image_input(&collection.id, None, &"f".repeat(64)))?;
                settings::set(conn, "last_collection", &collection.id)?;
                Ok(())
            })
            .expect("write data");
    }

    // Reopening the same app data directory preserves all data and does not
    // re-run or corrupt migrations.
    let state = AppState::initialize(root).expect("reopen app state");
    assert_eq!(state.db.schema_version().expect("version"), migrations::LATEST_VERSION);

    let (collections_list, image_count) = state
        .db
        .with_conn(|conn| {
            let collections_list = collections::list(conn)?;
            let image_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM images", [], |row| row.get(0))?;
            Ok((collections_list, image_count))
        })
        .expect("read data");

    assert_eq!(collections_list.len(), 1);
    assert_eq!(collections_list[0].name, "Persisted");
    assert_eq!(image_count, 1);

    let last = state
        .db
        .with_conn(|conn| settings::get(conn, "last_collection"))
        .expect("read setting")
        .expect("setting exists");
    assert_eq!(last.value, collections_list[0].id);
}

#[test]
fn storage_layout_stages_commits_and_cleans_originals() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path().join("app");
    let provider = LocalStorageProvider::new(&root);
    provider.ensure_layout().expect("ensure layout");

    for path in ["database", "library/images", "thumbnails", "previews", "cache", "tmp"] {
        assert!(root.join(path).is_dir(), "missing {path}");
    }

    let source_dir = tempdir().expect("source dir");
    let source = source_dir.path().join("photo.png");
    let original_bytes = b"\x89PNG\r\n\x1a\nfake image bytes";
    fs::write(&source, original_bytes).expect("write source");

    let image_id = Uuid::new_v4().to_string();
    let staged = provider
        .stage_original(&source, &image_id, ".PNG")
        .expect("stage original");
    assert_eq!(staged.extension(), "png");
    assert_eq!(staged.storage_key(), format!("images/{image_id}.png"));
    assert!(staged.path().is_file());
    assert!(staged.path().starts_with(provider.tmp_dir()));
    assert_eq!(fs::read(staged.path()).expect("read staged"), original_bytes);
    assert_eq!(fs::read(&source).expect("read source"), original_bytes);

    let key = provider
        .commit_staged_original(&staged)
        .expect("commit original");
    assert_eq!(key, staged.storage_key());
    assert!(!staged.path().exists());

    let resolved = provider.resolve_key(&key).expect("resolve key");
    assert_eq!(fs::read(&resolved).expect("read committed"), original_bytes);
    assert!(provider.key_exists(&key).expect("key exists"));

    // Never overwrite an existing original.
    assert!(matches!(
        provider.stage_original(&source, &image_id, "png").unwrap_err(),
        AppError::Conflict(_)
    ));

    // Discarding removes staged bytes without touching the library.
    let other_id = Uuid::new_v4().to_string();
    let staged_other = provider
        .stage_original(&source, &other_id, "png")
        .expect("stage other");
    provider
        .discard_staged_original(&staged_other)
        .expect("discard staged");
    assert!(!staged_other.path().exists());
    assert!(!provider.key_exists(staged_other.storage_key()).unwrap());

    // Cleanup removes leftovers in tmp.
    let leftover_id = Uuid::new_v4().to_string();
    let leftover = provider
        .stage_original(&source, &leftover_id, "jpg")
        .expect("stage leftover");
    assert_eq!(provider.cleanup_temp().expect("cleanup temp"), 1);
    assert!(!leftover.path().exists());

    assert!(provider.delete_key(&key).expect("delete key"));
    assert!(!provider.delete_key(&key).expect("delete missing key"));
    assert!(!provider.key_exists(&key).expect("key exists after delete"));
}

#[test]
fn storage_stores_resolves_and_deletes_derivatives() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path().join("app");
    let provider = LocalStorageProvider::new(&root);
    provider.ensure_layout().expect("layout");
    let image_id = Uuid::new_v4().to_string();

    assert!(provider
        .resolve_derivative(&image_id, DerivativeKind::Thumbnail)
        .expect("resolve missing")
        .is_none());

    let thumb_key = provider
        .store_derivative(&image_id, DerivativeKind::Thumbnail, b"thumb-v1")
        .expect("store thumbnail");
    assert_eq!(thumb_key, format!("thumbnails/{image_id}.webp"));
    let thumb_path = provider
        .resolve_derivative(&image_id, DerivativeKind::Thumbnail)
        .expect("resolve thumbnail")
        .expect("thumbnail exists");
    assert_eq!(fs::read(&thumb_path).expect("read thumbnail"), b"thumb-v1");

    // Derivative writes are atomic replacements, not append/overwrite in place.
    provider
        .store_derivative(&image_id, DerivativeKind::Thumbnail, b"thumb-v2")
        .expect("replace thumbnail");
    assert_eq!(fs::read(&thumb_path).expect("read thumbnail"), b"thumb-v2");

    let preview_key = provider
        .store_derivative(&image_id, DerivativeKind::Preview, b"preview")
        .expect("store preview");
    assert_eq!(preview_key, format!("previews/{image_id}.webp"));
    assert!(provider
        .resolve_derivative(&image_id, DerivativeKind::Preview)
        .expect("resolve preview")
        .is_some());

    assert!(provider.delete_key(&thumb_key).expect("delete thumbnail"));
    assert!(provider
        .resolve_derivative(&image_id, DerivativeKind::Thumbnail)
        .expect("resolve after delete")
        .is_none());
}

#[test]
fn storage_rejects_traversal_absolute_and_symlinks() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path().join("app");
    let provider = LocalStorageProvider::new(&root);
    provider.ensure_layout().expect("layout");

    let bad_keys = [
        "",
        "images/",
        "../escape.txt",
        "/etc/passwd",
        "images/../../escape.png",
        "images/./x.png",
        "images/..",
        "library/escape/new.png",
        "database/omamuse.db",
    ];
    for bad in bad_keys {
        assert!(provider.resolve_key(bad).is_err(), "resolve should reject {bad:?}");
        assert!(provider.key_exists(bad).is_err(), "exists should reject {bad:?}");
        assert!(provider.delete_key(bad).is_err(), "delete should reject {bad:?}");
    }

    let source_dir = tempdir().expect("source dir");
    let source = source_dir.path().join("file.png");
    fs::write(&source, b"x").expect("write source");

    assert!(provider.stage_original(&source, "not-a-uuid", "png").is_err());
    let image_id = Uuid::new_v4().to_string();
    assert!(provider.stage_original(&source, &image_id, "../png").is_err());
    assert!(provider.stage_original(source_dir.path(), &image_id, "png").is_err());
    assert!(provider
        .store_derivative("not-a-uuid", DerivativeKind::Thumbnail, b"x")
        .is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let outside = tempdir().expect("outside dir");
        let outside_file = outside.path().join("secret.txt");
        fs::write(&outside_file, b"secret").expect("write outside file");

        symlink(&outside_file, root.join("library/images/link.png")).expect("symlink file");
        assert!(provider.resolve_key("images/link.png").is_err());
        assert!(provider.key_exists("images/link.png").is_err());
        assert!(provider.delete_key("images/link.png").is_err());

        // A symlinked managed directory must not redirect writes outside root.
        let outside_dir = outside.path().join("dir");
        fs::create_dir_all(&outside_dir).expect("outside dir");
        let redirected_root = dir.path().join("redirected-app");
        fs::create_dir_all(redirected_root.join("library")).expect("library dir");
        symlink(&outside_dir, redirected_root.join("library/images")).expect("symlink images dir");
        let redirected = LocalStorageProvider::new(&redirected_root);
        redirected.ensure_layout().expect("layout with symlink");
        assert!(redirected.resolve_key("images/new.png").is_err());

        let source = source_dir.path().join("real.png");
        fs::write(&source, b"x").expect("write source");
        let staged_id = Uuid::new_v4().to_string();
        assert!(redirected.stage_original(&source, &staged_id, "png").is_err());
    }
}
