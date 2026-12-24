use std::collections::BTreeSet;
use std::fs::{self, File};

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use tempfile::tempdir;

use omamuse_lib::database::repositories::images;
use omamuse_lib::error::AppError;
use omamuse_lib::models::{Tone, UpdateImageDetailsInput};
use omamuse_lib::services::{image_service, library_service};
use omamuse_lib::state::AppState;
use omamuse_lib::storage::DerivativeKind;

fn setup() -> (tempfile::TempDir, AppState) {
    let dir = tempdir().expect("tempdir");
    let state = AppState::initialize(dir.path()).expect("initialize app state");
    (dir, state)
}

fn write_blocks_png(path: &std::path::Path) {
    let mut buffer = RgbaImage::new(30, 10);
    for y in 0..10 {
        for x in 0..30 {
            let pixel = if x < 10 {
                [16, 32, 64, 255]
            } else if x < 20 {
                [32, 160, 64, 255]
            } else {
                [255, 255, 255, 255]
            };
            buffer.put_pixel(x, y, Rgba(pixel));
        }
    }
    let mut file = File::create(path).expect("create png");
    DynamicImage::ImageRgba8(buffer)
        .write_to(&mut file, ImageFormat::Png)
        .expect("write png");
}

fn import_blocks(state: &AppState, collection_id: Option<&str>) -> (String, tempfile::TempDir, Vec<u8>) {
    let source_dir = tempdir().expect("source dir");
    let source = source_dir.path().join("blocks.png");
    write_blocks_png(&source);
    let original_bytes = fs::read(&source).expect("read source");
    let report = image_service::import_files(
        &state.db,
        state.storage.as_ref(),
        std::slice::from_ref(&source),
        collection_id,
    )
    .expect("import");
    assert_eq!(report.imported, 1, "report: {report:?}");
    let id = report.items[0].image_id.clone().expect("image id");
    (id, source_dir, original_bytes)
}

#[test]
fn image_details_reports_file_metadata_palette_collection_and_tags() {
    let (_dir, state) = setup();
    let collection = library_service::create_collection(&state.db, "Inspiration").expect("collection");
    let folder = library_service::create_folder(&state.db, &collection.id, None, "UI").expect("folder");
    let (image_id, _source_dir, original_bytes) = import_blocks(&state, Some(&collection.id));
    library_service::move_image(&state.db, &image_id, &collection.id, Some(&folder.id))
        .expect("move into folder");

    let details = image_service::get_image_details(&state.db, &image_id).expect("details");
    assert_eq!(details.id, image_id);
    assert_eq!(details.collection_id, collection.id);
    assert_eq!(details.collection_name, "Inspiration");
    assert_eq!(details.folder_id.as_deref(), Some(folder.id.as_str()));
    assert_eq!(details.folder_name.as_deref(), Some("UI"));
    assert_eq!(details.filename, "blocks.png");
    assert_eq!(details.storage_key, format!("images/{image_id}.png"));
    assert_eq!(details.mime_type, "image/png");
    assert_eq!(details.format, "PNG");
    assert_eq!(details.file_size, original_bytes.len() as i64);
    assert_eq!(details.width, 30);
    assert_eq!(details.height, 10);
    assert!((details.aspect_ratio - 3.0).abs() < 1e-9);
    assert!(!details.is_favorite);
    assert_eq!(details.tone, Tone::Mixed);
    assert_eq!(details.tags.len(), 0);
    assert_eq!(details.visual_theme, None);
    assert_eq!(details.design_scheme, None);
    assert_eq!(details.exif_json, None);
    assert_eq!(details.palette.len(), 3);
    assert_eq!(
        details.dominant_color.as_deref(),
        Some(details.palette[0].as_str())
    );
    assert_eq!(
        details.palette.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        ["#102040", "#20a040", "#ffffff"].into_iter().collect()
    );

    assert!(matches!(
        image_service::get_image_details(&state.db, "missing").unwrap_err(),
        AppError::NotFound(_)
    ));
}

#[test]
fn update_image_details_persists_user_fields_and_replaces_tags() {
    let (_dir, state) = setup();
    let (image_id, _source_dir, _original_bytes) = import_blocks(&state, None);
    let before = image_service::get_image_details(&state.db, &image_id).expect("details");

    let updated = image_service::update_image_details(
        &state.db,
        &image_id,
        &UpdateImageDetailsInput {
            title: Some("  My Title  ".to_string()),
            description: Some("  A description  ".to_string()),
            visual_theme: Some(" Warm ".to_string()),
            design_scheme: Some(" Nord ".to_string()),
            tags: vec![
                " Minimalist ".to_string(),
                "Dark".to_string(),
                "minimalist".to_string(),
                "".to_string(),
                "  ".to_string(),
                "Été".to_string(),
            ],
        },
    )
    .expect("update details");

    assert_eq!(updated.title.as_deref(), Some("My Title"));
    assert_eq!(updated.description.as_deref(), Some("A description"));
    assert_eq!(updated.visual_theme.as_deref(), Some("Warm"));
    assert_eq!(updated.design_scheme.as_deref(), Some("Nord"));
    let names: BTreeSet<&str> = updated.tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(names, ["Dark", "Minimalist", "Été"].into_iter().collect());
    assert_eq!(updated.tags.len(), 3);
    // Automatic metadata and palette are preserved by user metadata edits.
    assert_eq!(updated.tone, before.tone);
    assert_eq!(updated.dominant_color, before.dominant_color);
    assert_eq!(updated.palette, before.palette);

    // Persisted for a fresh read.
    let reloaded = image_service::get_image_details(&state.db, &image_id).expect("reload details");
    assert_eq!(reloaded.title, updated.title);
    assert_eq!(reloaded.visual_theme, updated.visual_theme);
    assert_eq!(reloaded.tags.len(), 3);

    // Clearing fields and replacing tags removes old associations; old tags
    // remain reusable in the tags table.
    let cleared = image_service::update_image_details(
        &state.db,
        &image_id,
        &UpdateImageDetailsInput {
            title: Some("   ".to_string()),
            description: None,
            visual_theme: None,
            design_scheme: Some("".to_string()),
            tags: vec!["Blue".to_string()],
        },
    )
    .expect("clear fields");
    assert_eq!(cleared.title, None);
    assert_eq!(cleared.description, None);
    assert_eq!(cleared.visual_theme, None);
    assert_eq!(cleared.design_scheme, None);
    assert_eq!(cleared.tags.len(), 1);
    assert_eq!(cleared.tags[0].name, "Blue");
    assert_eq!(cleared.tone, before.tone);
    assert_eq!(cleared.palette, before.palette);

    let all_tag_names: BTreeSet<String> = state
        .db
        .with_conn(|conn| {
            let tags = omamuse_lib::database::repositories::tags::list(conn)?;
            Ok(tags.into_iter().map(|tag| tag.name).collect())
        })
        .expect("list tags");
    assert!(all_tag_names.contains("Minimalist"));
    assert!(all_tag_names.contains("Dark"));
    assert!(all_tag_names.contains("Été"));
    assert!(all_tag_names.contains("Blue"));

    assert!(matches!(
        image_service::update_image_details(
            &state.db,
            "missing",
            &UpdateImageDetailsInput {
                title: Some("x".to_string()),
                description: None,
                visual_theme: None,
                design_scheme: None,
                tags: Vec::new(),
            },
        )
        .unwrap_err(),
        AppError::NotFound(_)
    ));
}

#[test]
fn delete_image_removes_records_and_files_and_restores_on_db_failure() {
    let (_dir, state) = setup();
    let (image_id, _source_dir, original_bytes) = import_blocks(&state, None);
    let details = image_service::get_image_details(&state.db, &image_id).expect("details");
    image_service::update_image_details(
        &state.db,
        &image_id,
        &UpdateImageDetailsInput {
            title: None,
            description: None,
            visual_theme: None,
            design_scheme: None,
            tags: vec!["KeepMe".to_string()],
        },
    )
    .expect("add tag");

    let original_path = state.storage.resolve_key(&details.storage_key).expect("resolve original");
    let thumb_path = state
        .storage
        .resolve_derivative(&image_id, DerivativeKind::Thumbnail)
        .expect("resolve thumb")
        .expect("thumb exists");
    let preview_path = state
        .storage
        .resolve_derivative(&image_id, DerivativeKind::Preview)
        .expect("resolve preview")
        .expect("preview exists");
    assert!(original_path.is_file());
    assert!(thumb_path.is_file());
    assert!(preview_path.is_file());

    // Simulate a database delete failure: managed files must be restored.
    state
        .db
        .with_conn(|conn| {
            conn.execute_batch(
                "CREATE TRIGGER fail_image_delete BEFORE DELETE ON images
                 BEGIN
                     SELECT RAISE(ABORT, 'simulated delete failure');
                 END;",
            )?;
            Ok(())
        })
        .expect("create trigger");

    let err = image_service::delete_image(&state.db, state.storage.as_ref(), &image_id).unwrap_err();
    assert!(err.to_string().contains("simulated delete failure"), "err: {err}");
    assert_eq!(fs::read(&original_path).expect("original restored"), original_bytes);
    assert!(thumb_path.is_file());
    assert!(preview_path.is_file());
    assert!(image_service::get_image_details(&state.db, &image_id).is_ok());

    state
        .db
        .with_conn(|conn| {
            conn.execute_batch("DROP TRIGGER fail_image_delete;")?;
            Ok(())
        })
        .expect("drop trigger");

    image_service::delete_image(&state.db, state.storage.as_ref(), &image_id).expect("delete");
    assert!(matches!(
        image_service::get_image_details(&state.db, &image_id).unwrap_err(),
        AppError::NotFound(_)
    ));
    assert!(!original_path.exists());
    assert!(!thumb_path.exists());
    assert!(!preview_path.exists());
    let remaining_tmp = fs::read_dir(state.storage.tmp_dir())
        .expect("read tmp")
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("delete-")
        })
        .count();
    assert_eq!(remaining_tmp, 0);

    // Tag rows survive image deletion; the collection is empty again.
    state
        .db
        .with_conn(|conn| {
            let tags = omamuse_lib::database::repositories::tags::list(conn)?;
            assert!(tags.iter().any(|tag| tag.name == "KeepMe"));
            let img = images::get(conn, &image_id);
            assert!(matches!(img, Err(AppError::NotFound(_))));
            Ok(())
        })
        .expect("check remaining rows");

    assert!(matches!(
        image_service::delete_image(&state.db, state.storage.as_ref(), &image_id).unwrap_err(),
        AppError::NotFound(_)
    ));
}

#[test]
fn export_image_copies_original_and_validates_destination() {
    let (_dir, state) = setup();
    let (image_id, _source_dir, original_bytes) = import_blocks(&state, None);
    let details = image_service::get_image_details(&state.db, &image_id).expect("details");
    let managed_original = state.storage.resolve_key(&details.storage_key).expect("resolve");

    let export_dir = tempdir().expect("export dir");
    let destination = export_dir.path().join("exported.png");
    let result = image_service::export_image(
        &state.db,
        state.storage.as_ref(),
        &image_id,
        destination.to_str().expect("path"),
    )
    .expect("export");
    assert_eq!(result, destination.to_string_lossy());
    assert_eq!(fs::read(&destination).expect("read exported"), original_bytes);
    assert_eq!(fs::read(&managed_original).expect("read original"), original_bytes);

    // Refuses to overwrite the managed original itself.
    assert!(matches!(
        image_service::export_image(
            &state.db,
            state.storage.as_ref(),
            &image_id,
            managed_original.to_str().expect("path"),
        )
        .unwrap_err(),
        AppError::InvalidInput(_)
    ));
    // Rejects directories, missing parents and empty destinations.
    assert!(matches!(
        image_service::export_image(
            &state.db,
            state.storage.as_ref(),
            &image_id,
            export_dir.path().to_str().expect("path"),
        )
        .unwrap_err(),
        AppError::InvalidInput(_)
    ));
    assert!(matches!(
        image_service::export_image(
            &state.db,
            state.storage.as_ref(),
            &image_id,
            export_dir
                .path()
                .join("missing/sub/export.png")
                .to_str()
                .expect("path"),
        )
        .unwrap_err(),
        AppError::InvalidInput(_)
    ));
    assert!(matches!(
        image_service::export_image(
            &state.db,
            state.storage.as_ref(),
            &image_id,
            "   ",
        )
        .unwrap_err(),
        AppError::InvalidInput(_)
    ));
    assert!(matches!(
        image_service::export_image(
            &state.db,
            state.storage.as_ref(),
            "missing",
            destination.to_str().expect("path"),
        )
        .unwrap_err(),
        AppError::NotFound(_)
    ));
}
