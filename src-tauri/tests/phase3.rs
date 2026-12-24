use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use tempfile::tempdir;

use omamuse_lib::database::repositories::{collections, images, metadata, palettes};
use omamuse_lib::error::AppError;
use omamuse_lib::models::{
    ImageMetadataInput, ImportItemStatus, ImportReport, Tone,
};
use omamuse_lib::services::{image_service, metadata_service};
use omamuse_lib::state::AppState;

fn setup() -> (tempfile::TempDir, AppState) {
    let dir = tempdir().expect("tempdir");
    let state = AppState::initialize(dir.path()).expect("initialize app state");
    (dir, state)
}

fn save_image(
    path: &Path,
    width: u32,
    height: u32,
    pixel: impl Fn(u32, u32) -> [u8; 4],
    format: ImageFormat,
) {
    let mut buffer = RgbaImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            buffer.put_pixel(x, y, Rgba(pixel(x, y)));
        }
    }
    let dynamic = DynamicImage::ImageRgba8(buffer);
    let mut file = File::create(path).expect("create image file");
    if format == ImageFormat::Jpeg {
        DynamicImage::ImageRgb8(dynamic.to_rgb8())
            .write_to(&mut file, format)
            .expect("write jpeg");
    } else {
        dynamic
            .write_to(&mut file, format)
            .expect("write image");
    }
}

fn import(state: &AppState, paths: &[PathBuf], collection_id: Option<&str>) -> ImportReport {
    image_service::import_files(&state.db, state.storage.as_ref(), paths, collection_id)
        .expect("import report")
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

fn managed_file_counts(root: &Path) -> (usize, usize, usize, usize) {
    (
        count_files(&root.join("library/images")),
        count_files(&root.join("thumbnails")),
        count_files(&root.join("previews")),
        count_files(&root.join("tmp")),
    )
}

fn save_blocks_png(path: &Path) {
    // Three equal vertical bands: dark blue, green, white.
    save_image(
        path,
        30,
        10,
        |x, _| {
            if x < 10 {
                [16, 32, 64, 255]
            } else if x < 20 {
                [32, 160, 64, 255]
            } else {
                [255, 255, 255, 255]
            }
        },
        ImageFormat::Png,
    );
}

#[test]
fn imports_png_with_metadata_derivatives_palette_and_preserved_original() {
    let (root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");
    let source = source_dir.path().join("blocks.png");
    save_blocks_png(&source);
    let original_bytes = fs::read(&source).expect("read source");

    let report = import(&state, std::slice::from_ref(&source), None);
    assert_eq!(report.total, 1);
    assert_eq!(report.imported, 1);
    assert_eq!(report.duplicates_skipped, 0);
    assert_eq!(report.failed, 0);
    assert_eq!(report.items.len(), 1);
    let item = &report.items[0];
    assert_eq!(item.status, ImportItemStatus::Imported);
    assert_eq!(item.filename, "blocks.png");
    let image_id = item.image_id.clone().expect("imported image id");

    let (image, meta, palette, collection_list) = state
        .db
        .with_conn(|conn| {
            let image = images::get(conn, &image_id)?;
            let meta = metadata::get(conn, &image_id)?;
            let palette = palettes::get(conn, &image_id)?;
            let collection_list = collections::list(conn)?;
            Ok((image, meta, palette, collection_list))
        })
        .expect("load imported records");

    // Default collection was created on demand.
    assert_eq!(collection_list.len(), 1);
    assert_eq!(collection_list[0].name, "Unsorted");
    assert_eq!(image.collection_id, collection_list[0].id);

    assert_eq!(image.filename, "blocks.png");
    assert_eq!(image.format, "PNG");
    assert_eq!(image.mime_type, "image/png");
    assert_eq!(image.width, 30);
    assert_eq!(image.height, 10);
    assert_eq!(image.file_size, original_bytes.len() as i64);
    assert!((image.aspect_ratio - 3.0).abs() < 1e-9);
    assert!(image.storage_key.starts_with("images/"));
    assert!(image.storage_key.ends_with(".png"));
    assert_eq!(image.content_hash.len(), 64);
    assert!(image
        .content_hash
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    assert!(!image.is_favorite);
    assert_eq!(image.folder_id, None);

    assert_eq!(meta.tone, Tone::Mixed);
    let expected_colors: BTreeSet<&str> = ["#102040", "#20a040", "#ffffff"].into_iter().collect();
    let actual_colors: BTreeSet<&str> = palette.iter().map(|c| c.hex_color.as_str()).collect();
    assert_eq!(actual_colors, expected_colors);
    assert_eq!(palette.len(), 3);
    assert_eq!(palette[0].position, 0);
    assert_eq!(palette[1].position, 1);
    assert_eq!(palette[2].position, 2);
    assert_eq!(meta.dominant_color.as_deref(), Some(palette[0].hex_color.as_str()));
    assert_eq!(meta.exif_json, None);

    // Original bytes are preserved unchanged in managed storage.
    assert_eq!(fs::read(&source).expect("source still exists"), original_bytes);
    let managed_original = state
        .storage
        .resolve_key(&image.storage_key)
        .expect("resolve original");
    assert_eq!(fs::read(managed_original).expect("read managed original"), original_bytes);

    // Thumbnail and preview are WebP derivatives at the original dimensions
    // for a small image (never upscaled).
    for (kind, directory) in [
        (omamuse_lib::storage::DerivativeKind::Thumbnail, "thumbnails"),
        (omamuse_lib::storage::DerivativeKind::Preview, "previews"),
    ] {
        let path = state
            .storage
            .resolve_derivative(&image_id, kind)
            .expect("resolve derivative")
            .expect("derivative exists");
        assert!(path.starts_with(root_dir.path().join(directory)));
        let bytes = fs::read(&path).expect("read derivative");
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WEBP");
        let decoded = image::load_from_memory(&bytes).expect("decode derivative");
        assert_eq!((decoded.width(), decoded.height()), (30, 10));
    }

    assert_eq!(managed_file_counts(root_dir.path()), (1, 1, 1, 0));
    let image_count = state
        .db
        .with_conn(|conn| Ok(images::list_all(conn)?.len()))
        .expect("count images");
    assert_eq!(image_count, 1);
}

#[test]
fn duplicate_imports_are_skipped_by_content_hash() {
    let (root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");
    let source = source_dir.path().join("blocks.png");
    save_blocks_png(&source);

    let first = import(&state, std::slice::from_ref(&source), None);
    assert_eq!(first.imported, 1);
    let existing_id = first.items[0].image_id.clone().expect("image id");

    // Same content under a different filename is still detected as a duplicate.
    let copy = source_dir.path().join("renamed-copy.png");
    fs::copy(&source, &copy).expect("copy file");
    let second = import(&state, &[copy], None);
    assert_eq!(second.total, 1);
    assert_eq!(second.imported, 0);
    assert_eq!(second.duplicates_skipped, 1);
    assert_eq!(second.failed, 0);
    assert_eq!(second.items[0].status, ImportItemStatus::Duplicate);
    assert_eq!(
        second.items[0].existing_image_id.as_deref(),
        Some(existing_id.as_str())
    );
    assert_eq!(second.items[0].image_id, None);

    // Duplicate within the same batch: first import wins, second is skipped.
    let source2 = source_dir.path().join("another.png");
    save_image(
        &source2,
        8,
        8,
        |_, _| [10, 200, 30, 255],
        ImageFormat::Png,
    );
    let batch = import(&state, &[source2.clone(), source2], None);
    assert_eq!(batch.total, 2);
    assert_eq!(batch.imported, 1);
    assert_eq!(batch.duplicates_skipped, 1);
    assert_eq!(batch.failed, 0);
    let new_id = batch.items[0].image_id.clone().expect("new image id");
    assert_eq!(
        batch.items[1].existing_image_id.as_deref(),
        Some(new_id.as_str())
    );

    let count = state
        .db
        .with_conn(|conn| Ok(images::list_all(conn)?.len()))
        .expect("count images");
    assert_eq!(count, 2);
    assert_eq!(managed_file_counts(root_dir.path()), (2, 2, 2, 0));
}

#[test]
fn batch_reports_invalid_corrupt_empty_missing_and_oversized_files_without_side_effects() {
    let (root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");

    let valid = source_dir.path().join("valid.png");
    save_blocks_png(&valid);

    let corrupt = source_dir.path().join("corrupt.png");
    fs::write(&corrupt, b"\x89PNG\r\n\x1a\nnot really a png").expect("write corrupt");

    let text = source_dir.path().join("notes.txt");
    fs::write(&text, b"plain text is not an image").expect("write text");

    let empty = source_dir.path().join("empty.png");
    fs::write(&empty, b"").expect("write empty");

    let missing = source_dir.path().join("missing.png");

    let oversized = source_dir.path().join("oversized.png");
    let oversized_file = File::create(&oversized).expect("create oversized");
    oversized_file
        .set_len(metadata_service::MAX_FILE_BYTES + 1)
        .expect("set sparse length");
    drop(oversized_file);

    let paths = vec![valid.clone(), corrupt, text, empty, missing, oversized];
    let report = import(&state, &paths, None);

    assert_eq!(report.total, 6);
    assert_eq!(report.imported, 1);
    assert_eq!(report.duplicates_skipped, 0);
    assert_eq!(report.failed, 5);
    assert_eq!(report.items.len(), 6);

    let statuses: Vec<ImportItemStatus> = report.items.iter().map(|item| item.status).collect();
    assert_eq!(statuses[0], ImportItemStatus::Imported);
    assert!(statuses[1..].iter().all(|status| *status == ImportItemStatus::Failed));
    for item in &report.items[1..] {
        assert!(item.message.is_some());
        assert!(item.image_id.is_none());
    }
    // The oversized file is rejected without reading its sparse contents.
    assert!(report.items[5]
        .message
        .as_deref()
        .unwrap_or("")
        .contains("too large"));

    let count = state
        .db
        .with_conn(|conn| Ok(images::list_all(conn)?.len()))
        .expect("count images");
    assert_eq!(count, 1);
    assert_eq!(managed_file_counts(root_dir.path()), (1, 1, 1, 0));
}

#[test]
fn exif_orientation_is_applied_to_dimensions_and_derivatives_but_not_original() {
    let (_root_dir, state) = setup();
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/orient6.jpg");
    let fixture_bytes = fs::read(&fixture).expect("read fixture");

    let report = import(&state, std::slice::from_ref(&fixture), None);
    assert_eq!(report.imported, 1, "report: {report:?}");
    let image_id = report.items[0].image_id.clone().expect("image id");

    let (image, meta, palette) = state
        .db
        .with_conn(|conn| {
            Ok((
                images::get(conn, &image_id)?,
                metadata::get(conn, &image_id)?,
                palettes::get(conn, &image_id)?,
            ))
        })
        .expect("load records");

    // Fixture is 6x3 stored; orientation 6 rotates 90° clockwise -> 3x6 display.
    assert_eq!(image.format, "JPEG");
    assert_eq!(image.mime_type, "image/jpeg");
    assert_eq!(image.width, 3);
    assert_eq!(image.height, 6);
    assert!((image.aspect_ratio - 0.5).abs() < 1e-9);

    let exif_json = meta.exif_json.as_deref().expect("EXIF JSON stored");
    let exif: serde_json::Value = serde_json::from_str(exif_json).expect("valid EXIF JSON");
    assert_eq!(exif.get("Make").and_then(|v| v.as_str()), Some("OmaMuseTest"));
    assert_eq!(exif.get("Model").and_then(|v| v.as_str()), Some("FixtureCam"));
    assert!(exif.get("Orientation").is_some());
    assert!(!palette.is_empty());

    // The original file bytes are untouched.
    assert_eq!(fs::read(&fixture).expect("fixture still exists"), fixture_bytes);
    let managed = state.storage.resolve_key(&image.storage_key).expect("resolve");
    assert_eq!(fs::read(managed).expect("read managed"), fixture_bytes);

    // Derivatives use the oriented display aspect ratio.
    for kind in [
        omamuse_lib::storage::DerivativeKind::Thumbnail,
        omamuse_lib::storage::DerivativeKind::Preview,
    ] {
        let path = state
            .storage
            .resolve_derivative(&image_id, kind)
            .expect("resolve derivative")
            .expect("derivative exists");
        let decoded = image::load_from_memory(&fs::read(path).expect("read derivative"))
            .expect("decode derivative");
        assert_eq!((decoded.width(), decoded.height()), (3, 6));
    }
}

#[test]
fn supports_gif_static_and_webp_inputs() {
    let (root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");
    let gif_fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.gif");

    let webp = source_dir.path().join("sample.webp");
    save_image(
        &webp,
        16,
        12,
        |x, y| [((x * 8) % 256) as u8, ((y * 12) % 256) as u8, 128, 255],
        ImageFormat::WebP,
    );

    let report = import(&state, &[gif_fixture, webp], None);
    assert_eq!(report.total, 2);
    assert_eq!(report.imported, 2, "report: {report:?}");
    assert_eq!(report.failed, 0);

    let formats: Vec<(String, i64, i64)> = report
        .items
        .iter()
        .map(|item| {
            let id = item.image_id.clone().expect("image id");
            let image = state
                .db
                .with_conn(|conn| images::get(conn, &id))
                .expect("get image");
            (image.format, image.width, image.height)
        })
        .collect();

    assert_eq!(formats, vec![("GIF".to_string(), 8, 6), ("WEBP".to_string(), 16, 12)]);
    assert_eq!(managed_file_counts(root_dir.path()), (2, 2, 2, 0));
}

#[test]
fn transparent_png_palette_excludes_transparent_pixels() {
    let (_root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");
    let path = source_dir.path().join("alpha.png");
    save_image(
        &path,
        4,
        4,
        |x, _| if x < 2 { [0, 0, 0, 0] } else { [255, 255, 255, 255] },
        ImageFormat::Png,
    );

    let report = import(&state, &[path], None);
    assert_eq!(report.imported, 1, "report: {report:?}");
    let id = report.items[0].image_id.clone().expect("image id");
    let (meta, palette) = state
        .db
        .with_conn(|conn| Ok((metadata::get(conn, &id)?, palettes::get(conn, &id)?)))
        .expect("load");
    assert_eq!(palette.len(), 1);
    assert_eq!(palette[0].hex_color, "#ffffff");
    assert_eq!(meta.dominant_color.as_deref(), Some("#ffffff"));
    assert_eq!(meta.tone, Tone::Light);
}

#[test]
fn large_image_derivatives_are_downscaled_and_preserve_aspect_ratio() {
    let (_root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");
    let path = source_dir.path().join("wide.png");
    save_image(&path, 2400, 1200, |_, _| [120, 90, 60, 255], ImageFormat::Png);

    let report = import(&state, &[path], None);
    assert_eq!(report.imported, 1, "report: {report:?}");
    let id = report.items[0].image_id.clone().expect("image id");

    let image = state
        .db
        .with_conn(|conn| images::get(conn, &id))
        .expect("get image");
    assert_eq!((image.width, image.height), (2400, 1200));

    let thumbnail_path = state
        .storage
        .resolve_derivative(&id, omamuse_lib::storage::DerivativeKind::Thumbnail)
        .expect("resolve thumbnail")
        .expect("thumbnail exists");
    let thumbnail = image::load_from_memory(&fs::read(thumbnail_path).expect("read thumbnail"))
        .expect("decode thumbnail");
    assert_eq!((thumbnail.width(), thumbnail.height()), (512, 256));

    let preview_path = state
        .storage
        .resolve_derivative(&id, omamuse_lib::storage::DerivativeKind::Preview)
        .expect("resolve preview")
        .expect("preview exists");
    let preview = image::load_from_memory(&fs::read(preview_path).expect("read preview"))
        .expect("decode preview");
    assert_eq!((preview.width(), preview.height()), (2048, 1024));
}

#[test]
fn regeneration_restores_palette_and_derivatives_without_touching_original() {
    let (_root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");
    let source = source_dir.path().join("blocks.png");
    save_blocks_png(&source);

    let report = import(&state, &[source], None);
    assert_eq!(report.imported, 1, "report: {report:?}");
    let id = report.items[0].image_id.clone().expect("image id");

    let (image, original_palette, original_meta) = state
        .db
        .with_conn(|conn| {
            Ok((
                images::get(conn, &id)?,
                palettes::get(conn, &id)?,
                metadata::get(conn, &id)?,
            ))
        })
        .expect("load");
    let managed_original = state.storage.resolve_key(&image.storage_key).expect("resolve");
    let original_bytes = fs::read(&managed_original).expect("read original");

    // Simulate stale palette/metadata while preserving user fields.
    state
        .db
        .with_conn(|conn| {
            metadata::set_user_fields(conn, &id, Some("Warm"), Some("Nord"))?;
            metadata::update(
                conn,
                &id,
                &ImageMetadataInput {
                    tone: Tone::Unknown,
                    dominant_color: None,
                    visual_theme: Some("Warm".to_string()),
                    design_scheme: Some("Nord".to_string()),
                    exif_json: None,
                },
            )?;
            palettes::replace(conn, &id, &["#000000".to_string()])?;
            Ok(())
        })
        .expect("corrupt palette");

    let regenerated = image_service::regenerate_palette(&state.db, state.storage.as_ref(), &id)
        .expect("regenerate palette");
    assert_eq!(regenerated.image_id, id);
    assert_eq!(regenerated.tone, original_meta.tone);
    let expected: BTreeSet<String> = original_palette.iter().map(|c| c.hex_color.clone()).collect();
    let actual: BTreeSet<String> = regenerated.colors.iter().cloned().collect();
    assert_eq!(actual, expected);
    assert_eq!(
        regenerated.dominant_color.as_deref(),
        Some(regenerated.colors[0].as_str())
    );

    let (meta_after, palette_after) = state
        .db
        .with_conn(|conn| Ok((metadata::get(conn, &id)?, palettes::get(conn, &id)?)))
        .expect("load regenerated");
    assert_eq!(meta_after.tone, original_meta.tone);
    assert_eq!(meta_after.visual_theme.as_deref(), Some("Warm"));
    assert_eq!(meta_after.design_scheme.as_deref(), Some("Nord"));
    assert_eq!(
        meta_after.dominant_color.as_deref(),
        Some(palette_after[0].hex_color.as_str())
    );

    // Delete derivatives and regenerate them from the original.
    for kind in [
        omamuse_lib::storage::DerivativeKind::Thumbnail,
        omamuse_lib::storage::DerivativeKind::Preview,
    ] {
        let path = state
            .storage
            .resolve_derivative(&id, kind)
            .expect("resolve")
            .expect("exists");
        let key = match kind {
            omamuse_lib::storage::DerivativeKind::Thumbnail => format!("thumbnails/{id}.webp"),
            omamuse_lib::storage::DerivativeKind::Preview => format!("previews/{id}.webp"),
        };
        assert_eq!(path, state.storage.resolve_key(&key).expect("key path"));
        assert!(state.storage.delete_key(&key).expect("delete derivative"));
    }
    let derivative_result =
        image_service::regenerate_derivatives(&state.db, state.storage.as_ref(), &id)
            .expect("regenerate derivatives");
    assert_eq!(derivative_result.thumbnail_key, format!("thumbnails/{id}.webp"));
    assert_eq!(derivative_result.preview_key, format!("previews/{id}.webp"));
    assert!(state
        .storage
        .resolve_derivative(&id, omamuse_lib::storage::DerivativeKind::Thumbnail)
        .expect("resolve")
        .is_some());
    assert_eq!(fs::read(&managed_original).expect("read original"), original_bytes);

    assert!(matches!(
        image_service::regenerate_palette(&state.db, state.storage.as_ref(), "missing")
            .unwrap_err(),
        AppError::NotFound(_)
    ));
}

#[test]
fn database_failure_during_import_cleans_up_files_and_rows() {
    let (root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");
    let source = source_dir.path().join("will-fail.png");
    save_blocks_png(&source);

    state
        .db
        .with_conn(|conn| {
            conn.execute_batch(
                "CREATE TRIGGER fail_image_insert BEFORE INSERT ON images
                 BEGIN
                     SELECT RAISE(ABORT, 'simulated image insert failure');
                 END;",
            )?;
            Ok(())
        })
        .expect("create trigger");

    let report = import(&state, &[source], None);
    assert_eq!(report.total, 1);
    assert_eq!(report.imported, 0);
    assert_eq!(report.failed, 1);
    let item = &report.items[0];
    assert_eq!(item.status, ImportItemStatus::Failed);
    assert!(item
        .message
        .as_deref()
        .unwrap_or("")
        .contains("simulated image insert failure"));

    let (image_count, metadata_count, palette_count) = state
        .db
        .with_conn(|conn| {
            let image_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM images", [], |row| row.get(0))?;
            let metadata_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM image_metadata", [], |row| row.get(0))?;
            let palette_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM color_palettes", [], |row| row.get(0))?;
            Ok((image_count, metadata_count, palette_count))
        })
        .expect("counts");
    assert_eq!(image_count, 0);
    assert_eq!(metadata_count, 0);
    assert_eq!(palette_count, 0);
    assert_eq!(managed_file_counts(root_dir.path()), (0, 0, 0, 0));
}

#[test]
fn explicit_collection_is_validated_and_used() {
    let (root_dir, state) = setup();
    let source_dir = tempdir().expect("source dir");
    let source = source_dir.path().join("blocks.png");
    save_blocks_png(&source);

    // Missing explicit collection rejects the batch before any file work.
    let err = image_service::import_files(
        &state.db,
        state.storage.as_ref(),
        std::slice::from_ref(&source),
        Some("missing-collection"),
    )
    .unwrap_err();
    assert!(matches!(err, AppError::NotFound(_)));
    assert_eq!(managed_file_counts(root_dir.path()), (0, 0, 0, 0));
    let collection_count = state
        .db
        .with_conn(|conn| Ok(collections::list(conn)?.len()))
        .expect("count collections");
    assert_eq!(collection_count, 0);

    let collection = state
        .db
        .with_conn(|conn| collections::create(conn, "UI", None))
        .expect("create collection");
    let report = import(&state, &[source], Some(&collection.id));
    assert_eq!(report.imported, 1);
    let id = report.items[0].image_id.clone().expect("image id");
    let image = state
        .db
        .with_conn(|conn| images::get(conn, &id))
        .expect("get image");
    assert_eq!(image.collection_id, collection.id);
    let collection_list = state
        .db
        .with_conn(|conn| Ok(collections::list(conn)?))
        .expect("list collections");
    assert_eq!(collection_list.len(), 1, "no Unsorted collection created");
    assert_eq!(collection_list[0].name, "UI");

    // Empty batch returns an empty report without creating a default collection.
    let empty_state_dir = tempdir().expect("empty state dir");
    let empty_state = AppState::initialize(empty_state_dir.path()).expect("init empty state");
    let empty_report = import(&empty_state, &[], None);
    assert_eq!(empty_report.total, 0);
    assert_eq!(empty_report.items.len(), 0);
    let empty_collections = empty_state
        .db
        .with_conn(|conn| Ok(collections::list(conn)?.len()))
        .expect("empty list");
    assert_eq!(empty_collections, 0);
}
