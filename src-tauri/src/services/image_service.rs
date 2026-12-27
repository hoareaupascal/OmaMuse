use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use image::DynamicImage;
use rusqlite::Connection;
use uuid::Uuid;

use crate::database::repositories::{
    collections, folders, image_sets, images, metadata, palettes, tags,
};
use crate::database::validation::normalize_tag_name;
use crate::database::Database;
use crate::error::{AppError, Result};
use crate::models::{
    DerivativeResult, Image, ImageDetails, ImageMetadataInput, ImportItemResult, ImportItemStatus,
    ImportReport, NewImage, PaletteResult, TagSummary, Tone, UpdateImageDetailsInput,
};
use crate::services::{color_service, metadata_service, set_service, thumbnail_service};
use crate::storage::{DerivativeKind, StorageProvider};

pub const DEFAULT_COLLECTION_NAME: &str = "Unsorted";

enum ImportOutcome {
    Imported(String),
    Duplicate(String),
}

/// Resolve the destination collection for an import batch. An explicit
/// collection ID must exist; otherwise the default "Unsorted" collection is
/// reused or created on demand.
fn resolve_destination_collection(db: &Database, collection_id: Option<&str>) -> Result<String> {
    db.with_conn(|conn| {
        if let Some(id) = collection_id {
            collections::get(conn, id)?;
            return Ok(id.to_string());
        }
        if let Some(existing) = collections::list(conn)?
            .into_iter()
            .find(|collection| collection.name == DEFAULT_COLLECTION_NAME)
        {
            return Ok(existing.id);
        }
        let created = collections::create(
            conn,
            DEFAULT_COLLECTION_NAME,
            Some("Default collection for imported images"),
        )?;
        Ok(created.id)
    })
}

fn compute_content_hash(path: &Path) -> Result<String> {
    let mut file = File::open(path)
        .map_err(|err| AppError::Image(format!("cannot read image file: {err}")))?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|err| AppError::Image(format!("cannot read image file: {err}")))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

fn failed_item(path: &Path, message: impl Into<String>) -> ImportItemResult {
    ImportItemResult {
        source_path: path.to_string_lossy().to_string(),
        filename: path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_string(),
        status: ImportItemStatus::Failed,
        image_id: None,
        existing_image_id: None,
        message: Some(message.into()),
    }
}

fn import_inner(
    db: &Database,
    storage: &dyn StorageProvider,
    path: &Path,
    filename: &str,
    destination_collection: &str,
    destination_folder: Option<&str>,
) -> Result<ImportOutcome> {
    let file_metadata = fs::metadata(path)
        .map_err(|err| AppError::Image(format!("cannot read file: {err}")))?;
    if !file_metadata.is_file() {
        return Err(AppError::InvalidInput(
            "source is not a regular file".to_string(),
        ));
    }
    let file_size = file_metadata.len();
    if file_size == 0 {
        return Err(AppError::Image("file is empty".to_string()));
    }
    if file_size > metadata_service::MAX_FILE_BYTES {
        return Err(AppError::Image(format!(
            "file is too large ({} bytes; maximum {})",
            file_size,
            metadata_service::MAX_FILE_BYTES
        )));
    }

    let content_hash = compute_content_hash(path)?;
    let existing = db.with_conn(|conn| images::find_by_content_hash(conn, &content_hash))?;
    if let Some(existing) = existing {
        return Ok(ImportOutcome::Duplicate(existing.id));
    }

    // Content-based format detection and header dimension checks happen before
    // any managed copy is staged.
    let (format_info, _header_width, _header_height) =
        metadata_service::detect_format_and_dimensions(path)?;

    let exif = metadata_service::read_exif(path);
    let decoded = metadata_service::decode_oriented(path, exif.orientation)?;
    let width = decoded.width();
    let height = decoded.height();
    if width == 0 || height == 0 {
        return Err(AppError::Image("image has zero dimensions".to_string()));
    }

    let palette = color_service::extract_palette(&decoded);
    let derivatives = thumbnail_service::generate_derivatives(&decoded)?;
    drop(decoded);

    let image_id = Uuid::new_v4().to_string();
    let staged = storage.stage_original(path, &image_id, format_info.extension)?;

    let mut committed_key: Option<String> = None;
    let mut derivative_keys: Vec<String> = Vec::new();

    let persisted: Result<()> = (|| {
        let storage_key = storage.commit_staged_original(&staged)?;
        committed_key = Some(storage_key.clone());

        let thumbnail_key =
            storage.store_derivative(&image_id, DerivativeKind::Thumbnail, &derivatives.thumbnail)?;
        derivative_keys.push(thumbnail_key);
        let preview_key =
            storage.store_derivative(&image_id, DerivativeKind::Preview, &derivatives.preview)?;
        derivative_keys.push(preview_key);

        let dominant = palette.colors.first().cloned();
        let new_image = NewImage {
            collection_id: destination_collection.to_string(),
            folder_id: destination_folder.map(str::to_string),
            filename: filename.to_string(),
            title: None,
            description: None,
            storage_key: storage_key.clone(),
            content_hash: content_hash.clone(),
            mime_type: format_info.mime_type.to_string(),
            format: format_info.label.to_string(),
            file_size: file_size as i64,
            width: width as i64,
            height: height as i64,
        };
        let metadata_input = ImageMetadataInput {
            tone: palette.tone,
            dominant_color: dominant,
            visual_theme: None,
            design_scheme: None,
            exif_json: exif.json.clone(),
        };

        db.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            images::create_with_id(&tx, &image_id, &new_image)?;
            metadata::create(&tx, &image_id, &metadata_input)?;
            if !palette.colors.is_empty() {
                palettes::replace_with_conn(&tx, &image_id, &palette.colors)?;
            }
            tx.commit()?;
            Ok(())
        })
    })();

    if let Err(err) = persisted {
        // Best-effort cleanup so a failed import never leaves orphaned files
        // or partial database records (the transaction already rolled back).
        for key in &derivative_keys {
            let _ = storage.delete_key(key);
        }
        if let Some(key) = &committed_key {
            let _ = storage.delete_key(key);
        }
        let _ = storage.discard_staged_original(&staged);
        return Err(err);
    }

    Ok(ImportOutcome::Imported(image_id))
}

fn import_one(
    db: &Database,
    storage: &dyn StorageProvider,
    path: &Path,
    destination_collection: &str,
    destination_folder: Option<&str>,
) -> ImportItemResult {
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string);
    let Some(filename) = filename else {
        return failed_item(path, "file has no usable filename");
    };

    match import_inner(
        db,
        storage,
        path,
        &filename,
        destination_collection,
        destination_folder,
    ) {
        Ok(ImportOutcome::Imported(image_id)) => ImportItemResult {
            source_path: path.to_string_lossy().to_string(),
            filename,
            status: ImportItemStatus::Imported,
            image_id: Some(image_id),
            existing_image_id: None,
            message: None,
        },
        Ok(ImportOutcome::Duplicate(existing_image_id)) => ImportItemResult {
            source_path: path.to_string_lossy().to_string(),
            filename,
            status: ImportItemStatus::Duplicate,
            image_id: None,
            existing_image_id: Some(existing_image_id),
            message: Some("Duplicate of an existing image; skipped".to_string()),
        },
        Err(err) => ImportItemResult {
            source_path: path.to_string_lossy().to_string(),
            filename,
            status: ImportItemStatus::Failed,
            image_id: None,
            existing_image_id: None,
            message: Some(err.to_string()),
        },
    }
}

/// Import one or more image files locally. Per-file failures are reported in
/// the returned report without aborting the rest of the batch. Returns an
/// error only when the destination collection cannot be resolved or when
/// grouping a multi-file batch into an image set fails.
///
/// A single selected file keeps the original single-image behavior. When more
/// than one file is selected and at least two images import successfully, one
/// image set is created in selection order with the first image as cover.
pub fn import_files(
    db: &Database,
    storage: &dyn StorageProvider,
    paths: &[PathBuf],
    collection_id: Option<&str>,
) -> Result<ImportReport> {
    import_files_with_title(db, storage, paths, collection_id, None)
}

pub fn import_files_with_title(
    db: &Database,
    storage: &dyn StorageProvider,
    paths: &[PathBuf],
    collection_id: Option<&str>,
    set_title: Option<&str>,
) -> Result<ImportReport> {
    if paths.is_empty() {
        return Ok(ImportReport::empty());
    }
    let destination_collection = resolve_destination_collection(db, collection_id)?;
    let mut report = ImportReport {
        total: paths.len(),
        imported: 0,
        duplicates_skipped: 0,
        failed: 0,
        set_id: None,
        items: Vec::with_capacity(paths.len()),
    };
    let mut imported_ids: Vec<String> = Vec::new();
    for path in paths {
        let item = import_one(db, storage, path, &destination_collection, None);
        match item.status {
            ImportItemStatus::Imported => {
                report.imported += 1;
                if let Some(image_id) = &item.image_id {
                    imported_ids.push(image_id.clone());
                }
            }
            ImportItemStatus::Duplicate => report.duplicates_skipped += 1,
            ImportItemStatus::Failed => report.failed += 1,
        }
        report.items.push(item);
    }
    if paths.len() > 1 && imported_ids.len() >= 2 {
        let set_id = set_service::create_set_from_imported(
            db,
            &destination_collection,
            None,
            set_title,
            &imported_ids,
        )?;
        report.set_id = Some(set_id);
    }
    Ok(report)
}

/// Import additional image files directly into an existing image set. Each
/// successfully imported image is appended to the set in selection order;
/// duplicates and failed files are reported per item.
pub fn import_files_into_set(
    db: &Database,
    storage: &dyn StorageProvider,
    set_id: &str,
    paths: &[PathBuf],
) -> Result<ImportReport> {
    if paths.is_empty() {
        return Ok(ImportReport::empty());
    }
    let set = db.with_conn(|conn| image_sets::get(conn, set_id))?;
    let mut report = ImportReport {
        total: paths.len(),
        imported: 0,
        duplicates_skipped: 0,
        failed: 0,
        set_id: Some(set.id.clone()),
        items: Vec::with_capacity(paths.len()),
    };
    let mut imported_ids: Vec<String> = Vec::new();
    for path in paths {
        let item = import_one(
            db,
            storage,
            path,
            &set.collection_id,
            set.folder_id.as_deref(),
        );
        match item.status {
            ImportItemStatus::Imported => {
                report.imported += 1;
                if let Some(image_id) = &item.image_id {
                    imported_ids.push(image_id.clone());
                }
            }
            ImportItemStatus::Duplicate => report.duplicates_skipped += 1,
            ImportItemStatus::Failed => report.failed += 1,
        }
        report.items.push(item);
    }
    if !imported_ids.is_empty() {
        if let Err(err) = set_service::add_imported_to_set(db, set_id, &imported_ids) {
            for image_id in &imported_ids {
                let _ = delete_image(db, storage, image_id);
            }
            return Err(err);
        }
    }
    Ok(report)
}

fn load_managed_original(
    db: &Database,
    storage: &dyn StorageProvider,
    image_id: &str,
) -> Result<(Image, DynamicImage, metadata_service::ExifInfo)> {
    let image = db.with_conn(|conn| images::get(conn, image_id))?;
    if !storage.key_exists(&image.storage_key)? {
        return Err(AppError::NotFound(format!(
            "managed original for image {image_id}"
        )));
    }
    let original_path = storage.resolve_key(&image.storage_key)?;
    let exif = metadata_service::read_exif(&original_path);
    let decoded = metadata_service::decode_oriented(&original_path, exif.orientation)?;
    Ok((image, decoded, exif))
}

/// Re-extract the palette and tone from the managed original, updating palette
/// rows and image metadata while preserving user-defined fields. Never
/// modifies the original file.
pub fn regenerate_palette(
    db: &Database,
    storage: &dyn StorageProvider,
    image_id: &str,
) -> Result<PaletteResult> {
    let (_image, decoded, exif) = load_managed_original(db, storage, image_id)?;
    let palette = color_service::extract_palette(&decoded);
    let dominant = palette.colors.first().cloned();

    db.with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        let existing = match metadata::get(&tx, image_id) {
            Ok(existing) => Some(existing),
            Err(AppError::NotFound(_)) => None,
            Err(err) => return Err(err),
        };
        let input = match &existing {
            Some(existing) => ImageMetadataInput {
                tone: palette.tone,
                dominant_color: dominant.clone(),
                visual_theme: existing.visual_theme.clone(),
                design_scheme: existing.design_scheme.clone(),
                exif_json: existing.exif_json.clone().or_else(|| exif.json.clone()),
            },
            None => ImageMetadataInput {
                tone: palette.tone,
                dominant_color: dominant.clone(),
                visual_theme: None,
                design_scheme: None,
                exif_json: exif.json.clone(),
            },
        };
        if existing.is_some() {
            metadata::update_with_conn(&tx, image_id, &input)?;
        } else {
            metadata::create(&tx, image_id, &input)?;
        }
        palettes::replace_with_conn(&tx, image_id, &palette.colors)?;
        tx.commit()?;
        Ok(())
    })?;

    Ok(PaletteResult {
        image_id: image_id.to_string(),
        colors: palette.colors,
        tone: palette.tone,
        dominant_color: dominant,
    })
}

/// Regenerate thumbnail and preview derivatives from the managed original,
/// applying current orientation metadata. Overwrites only derivatives.
pub fn regenerate_derivatives(
    db: &Database,
    storage: &dyn StorageProvider,
    image_id: &str,
) -> Result<DerivativeResult> {
    let (_image, decoded, _exif) = load_managed_original(db, storage, image_id)?;
    let derivatives = thumbnail_service::generate_derivatives(&decoded)?;
    let thumbnail_key =
        storage.store_derivative(image_id, DerivativeKind::Thumbnail, &derivatives.thumbnail)?;
    let preview_key =
        storage.store_derivative(image_id, DerivativeKind::Preview, &derivatives.preview)?;
    Ok(DerivativeResult {
        image_id: image_id.to_string(),
        thumbnail_key,
        preview_key,
    })
}

fn clean_optional(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

pub(crate) fn image_details_with_conn(conn: &Connection, image_id: &str) -> Result<ImageDetails> {
    let image = images::get(conn, image_id)?;
    let collection = collections::get(conn, &image.collection_id)?;
    let folder_name = match &image.folder_id {
        Some(folder_id) => Some(folders::get(conn, folder_id)?.name),
        None => None,
    };
    let (tone, dominant_color, visual_theme, design_scheme, exif_json) =
        match metadata::get(conn, image_id) {
            Ok(meta) => (
                meta.tone,
                meta.dominant_color,
                meta.visual_theme,
                meta.design_scheme,
                meta.exif_json,
            ),
            Err(AppError::NotFound(_)) => (Tone::Unknown, None, None, None, None),
            Err(err) => return Err(err),
        };
    let palette: Vec<String> = palettes::get(conn, image_id)?
        .into_iter()
        .map(|color| color.hex_color)
        .collect();
    let tag_list: Vec<TagSummary> = tags::list_for_image(conn, image_id)?
        .into_iter()
        .map(|tag| TagSummary {
            id: tag.id,
            name: tag.name,
        })
        .collect();

    Ok(ImageDetails {
        id: image.id,
        collection_id: collection.id,
        collection_name: collection.name,
        folder_id: image.folder_id,
        folder_name,
        filename: image.filename,
        title: image.title,
        description: image.description,
        storage_key: image.storage_key,
        mime_type: image.mime_type,
        format: image.format,
        file_size: image.file_size,
        width: image.width,
        height: image.height,
        aspect_ratio: image.aspect_ratio,
        is_favorite: image.is_favorite,
        tone,
        dominant_color,
        visual_theme,
        design_scheme,
        exif_json,
        tags: tag_list,
        palette,
        created_at: image.created_at,
        updated_at: image.updated_at,
    })
}

/// Full inspector payload for the image detail viewer.
pub fn get_image_details(db: &Database, image_id: &str) -> Result<ImageDetails> {
    db.with_conn(|conn| image_details_with_conn(conn, image_id))
}

/// Update user-defined metadata (title, description, visual theme, design
/// scheme and tag names). Empty optional fields clear their value; tag names
/// are normalized, deduplicated case-insensitively and created on demand.
/// Tone, dominant color, EXIF and palette are preserved.
pub fn update_image_details(
    db: &Database,
    image_id: &str,
    input: &UpdateImageDetailsInput,
) -> Result<ImageDetails> {
    let title = clean_optional(input.title.as_deref()).map(str::to_string);
    let description = clean_optional(input.description.as_deref()).map(str::to_string);
    let visual_theme = clean_optional(input.visual_theme.as_deref()).map(str::to_string);
    let design_scheme = clean_optional(input.design_scheme.as_deref()).map(str::to_string);

    // Validate/normalize tags before starting the transaction.
    let mut seen = HashSet::new();
    let mut normalized_names: Vec<(String, String)> = Vec::new();
    for raw in &input.tags {
        if raw.trim().is_empty() {
            continue;
        }
        let (display, normalized) = normalize_tag_name(raw)?;
        if seen.insert(normalized.clone()) {
            normalized_names.push((display, normalized));
        }
    }

    db.with_conn(|conn| {
        let _image = images::get(conn, image_id)?;
        if image_sets::find_set_for_image(conn, image_id)?.is_some() {
            return Err(AppError::Conflict(
                "Image belongs to an image set. Edit the set metadata instead.".to_string(),
            ));
        }
        let tx = conn.unchecked_transaction()?;

        images::update_details(&tx, image_id, title.as_deref(), description.as_deref())?;

        let existing_meta = match metadata::get(&tx, image_id) {
            Ok(meta) => Some(meta),
            Err(AppError::NotFound(_)) => None,
            Err(err) => return Err(err),
        };
        let meta_input = match &existing_meta {
            Some(meta) => ImageMetadataInput {
                tone: meta.tone,
                dominant_color: meta.dominant_color.clone(),
                visual_theme: visual_theme.clone(),
                design_scheme: design_scheme.clone(),
                exif_json: meta.exif_json.clone(),
            },
            None => ImageMetadataInput {
                tone: Tone::Unknown,
                dominant_color: None,
                visual_theme: visual_theme.clone(),
                design_scheme: design_scheme.clone(),
                exif_json: None,
            },
        };
        if existing_meta.is_some() {
            metadata::update_with_conn(&tx, image_id, &meta_input)?;
        } else {
            metadata::create(&tx, image_id, &meta_input)?;
        }

        let mut tag_ids: Vec<String> = Vec::with_capacity(normalized_names.len());
        for (display, _normalized) in &normalized_names {
            let tag = match tags::find_by_name(&tx, display)? {
                Some(existing) => existing,
                None => tags::create(&tx, display)?,
            };
            tag_ids.push(tag.id);
        }
        tags::set_for_image_with_conn(&tx, image_id, &tag_ids)?;

        tx.commit()?;
        image_details_with_conn(conn, image_id)
    })
}

/// Rename an image's existing managed files (original, thumbnail, preview)
/// into `tmp/` for safe deletion. On any failure, already-staged files are
/// restored before returning the error.
pub(crate) fn stage_image_files(
    storage: &dyn StorageProvider,
    image: &Image,
) -> Result<Vec<(PathBuf, PathBuf)>> {
    let mut managed_paths: Vec<PathBuf> = Vec::new();
    let original_path = storage.resolve_key(&image.storage_key)?;
    if original_path.exists() {
        managed_paths.push(original_path);
    }
    for kind in [DerivativeKind::Thumbnail, DerivativeKind::Preview] {
        if let Some(path) = storage.resolve_derivative(&image.id, kind)? {
            managed_paths.push(path);
        }
    }

    let tmp_dir = storage.tmp_dir();
    fs::create_dir_all(&tmp_dir)?;
    let mut staged: Vec<(PathBuf, PathBuf)> = Vec::new();
    for path in &managed_paths {
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("file");
        let staged_path = tmp_dir.join(format!("delete-{}-{file_name}", Uuid::new_v4()));
        if let Err(err) = fs::rename(path, &staged_path) {
            restore_staged_files(&staged);
            return Err(AppError::Storage(format!(
                "failed to stage {} for deletion: {err}",
                path.display()
            )));
        }
        staged.push((path.clone(), staged_path));
    }
    Ok(staged)
}

pub(crate) fn restore_staged_files(staged: &[(PathBuf, PathBuf)]) {
    for (original, staged_path) in staged.iter().rev() {
        let _ = fs::rename(staged_path, original);
    }
}

pub(crate) fn remove_staged_files(staged: &[(PathBuf, PathBuf)]) {
    for (_, staged_path) in staged {
        let _ = fs::remove_file(staged_path);
    }
}

/// Delete an image and its managed files safely.
///
/// Managed files are first renamed into the temporary directory; the database
/// row is then deleted in its own transaction. If the database delete fails,
/// the renamed files are restored. On success the staged files are removed.
/// Images that belong to an image set must be removed from the set (or the
/// whole set deleted) so sets never lose their cover or ordering invariants.
pub fn delete_image(db: &Database, storage: &dyn StorageProvider, image_id: &str) -> Result<()> {
    let membership = db.with_conn(|conn| image_sets::find_set_for_image(conn, image_id))?;
    if membership.is_some() {
        return Err(AppError::Conflict(
            "Image belongs to an image set. Remove it from the set or delete the set instead."
                .to_string(),
        ));
    }
    let image = db.with_conn(|conn| images::get(conn, image_id))?;
    let staged = stage_image_files(storage, &image)?;

    match db.with_conn(|conn| images::delete(conn, image_id).map(|_| ())) {
        Ok(()) => {
            remove_staged_files(&staged);
            Ok(())
        }
        Err(err) => {
            restore_staged_files(&staged);
            Err(err)
        }
    }
}

/// Export a copy of the managed original to a user-selected destination.
/// Never overwrites the managed original itself.
pub fn export_image(
    db: &Database,
    storage: &dyn StorageProvider,
    image_id: &str,
    destination: &str,
) -> Result<String> {
    let destination = destination.trim();
    if destination.is_empty() {
        return Err(AppError::InvalidInput(
            "export destination is empty".to_string(),
        ));
    }
    let image = db.with_conn(|conn| images::get(conn, image_id))?;
    let source = storage.resolve_key(&image.storage_key)?;
    if !source.is_file() {
        return Err(AppError::NotFound(format!(
            "managed original for image {image_id}"
        )));
    }
    let destination_path = PathBuf::from(destination);
    if destination_path.is_dir() {
        return Err(AppError::InvalidInput(
            "export destination is a directory".to_string(),
        ));
    }
    if let Some(parent) = destination_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            return Err(AppError::InvalidInput(
                "export destination folder does not exist".to_string(),
            ));
        }
    }
    if destination_path.exists() {
        let canonical_destination = fs::canonicalize(&destination_path)
            .map_err(|err| AppError::Storage(format!("cannot resolve export destination: {err}")))?;
        let canonical_source = fs::canonicalize(&source)
            .map_err(|err| AppError::Storage(format!("cannot resolve managed original: {err}")))?;
        if canonical_destination == canonical_source {
            return Err(AppError::InvalidInput(
                "export destination must not overwrite the managed original".to_string(),
            ));
        }
    }
    fs::copy(&source, &destination_path)
        .map_err(|err| AppError::Storage(format!("failed to export image: {err}")))?;
    Ok(destination_path.to_string_lossy().to_string())
}
