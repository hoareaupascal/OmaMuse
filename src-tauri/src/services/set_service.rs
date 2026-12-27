use std::collections::HashSet;
use std::path::PathBuf;

use rusqlite::{params, Connection};

use crate::database::repositories::{
    collections, folders, image_sets, images, metadata, tags,
};
use crate::database::validation::normalize_tag_name;
use crate::database::Database;
use crate::error::{AppError, Result};
use crate::models::{
    GalleryImage, ImageDetails, ImageMetadataInput, ImageSetDetails, NewImageSet, TagSummary,
    Tone, UpdateImageSetInput,
};
use crate::services::image_service;
use crate::storage::StorageProvider;

fn clean_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn details_with_conn(conn: &Connection, set_id: &str) -> Result<ImageSetDetails> {
    let set = image_sets::get(conn, set_id)?;
    let collection = collections::get(conn, &set.collection_id)?;
    let folder_name = match &set.folder_id {
        Some(folder_id) => Some(folders::get(conn, folder_id)?.name),
        None => None,
    };
    let tag_list: Vec<TagSummary> = image_sets::list_tags(conn, set_id)?
        .into_iter()
        .map(|tag| TagSummary {
            id: tag.id,
            name: tag.name,
        })
        .collect();
    let member_ids = image_sets::list_member_ids(conn, set_id)?;
    let mut member_images: Vec<ImageDetails> = Vec::with_capacity(member_ids.len());
    for image_id in member_ids {
        member_images.push(image_service::image_details_with_conn(conn, &image_id)?);
    }
    Ok(ImageSetDetails {
        id: set.id,
        collection_id: collection.id,
        collection_name: collection.name,
        folder_id: set.folder_id,
        folder_name,
        title: set.title,
        description: set.description,
        visual_theme: set.visual_theme,
        design_scheme: set.design_scheme,
        is_favorite: set.is_favorite,
        cover_image_id: set.cover_image_id,
        tags: tag_list,
        images: member_images,
        created_at: set.created_at,
        updated_at: set.updated_at,
    })
}

pub fn get_image_set_details(db: &Database, set_id: &str) -> Result<ImageSetDetails> {
    db.with_conn(|conn| details_with_conn(conn, set_id))
}

/// Create a set from newly imported image IDs (already persisted as image
/// rows) in selection order. The first image is the default cover.
pub fn create_set_from_imported(
    db: &Database,
    collection_id: &str,
    folder_id: Option<&str>,
    title: Option<&str>,
    image_ids: &[String],
) -> Result<String> {
    if image_ids.len() < 2 {
        return Err(AppError::InvalidInput(
            "an image set requires at least two images".to_string(),
        ));
    }
    db.with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        let mut seen = HashSet::new();
        for image_id in image_ids {
            if !seen.insert(image_id.clone()) {
                return Err(AppError::InvalidInput(
                    "an image cannot appear twice in a set".to_string(),
                ));
            }
            let _image = images::get(&tx, image_id)?;
            if image_sets::find_set_for_image(&tx, image_id)?.is_some() {
                return Err(AppError::Conflict(format!(
                    "image {image_id} already belongs to an image set"
                )));
            }
        }

        let set = image_sets::create(
            &tx,
            &NewImageSet {
                collection_id: collection_id.to_string(),
                folder_id: folder_id.map(str::to_string),
                title: title.map(str::to_string),
                description: None,
                visual_theme: None,
                design_scheme: None,
                cover_image_id: image_ids[0].clone(),
            },
        )?;

        for (position, image_id) in image_ids.iter().enumerate() {
            image_sets::add_member(&tx, &set.id, image_id, position as i64)?;
            tx.execute(
                "UPDATE images
                 SET collection_id = ?1, folder_id = ?2,
                     title = NULL, description = NULL, is_favorite = 0,
                     updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
                 WHERE id = ?3",
                params![collection_id, folder_id, image_id],
            )?;
        }
        tx.commit()?;
        Ok(set.id)
    })
}

/// Append imported image IDs to an existing set at the end of its order.
pub fn add_imported_to_set(db: &Database, set_id: &str, image_ids: &[String]) -> Result<()> {
    if image_ids.is_empty() {
        return Ok(());
    }
    db.with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        let set = image_sets::get(&tx, set_id)?;
        let mut position = image_sets::member_count(&tx, set_id)?;
        for image_id in image_ids {
            let _image = images::get(&tx, image_id)?;
            if image_sets::find_set_for_image(&tx, image_id)?.is_some() {
                return Err(AppError::Conflict(format!(
                    "image {image_id} already belongs to an image set"
                )));
            }
            tx.execute(
                "UPDATE images
                 SET collection_id = ?1, folder_id = ?2,
                     title = NULL, description = NULL, is_favorite = 0,
                     updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
                 WHERE id = ?3",
                params![set.collection_id, set.folder_id, image_id],
            )?;
            image_sets::add_member(&tx, set_id, image_id, position)?;
            position += 1;
        }
        image_sets::touch(&tx, set_id)?;
        tx.commit()?;
        Ok(())
    })
}

/// Update shared set metadata (title, description, visual theme, design scheme
/// and tags). Blank optional fields clear their value; tags are normalized,
/// deduplicated case-insensitively and reused/created on demand.
pub fn update_image_set_details(
    db: &Database,
    set_id: &str,
    input: &UpdateImageSetInput,
) -> Result<ImageSetDetails> {
    let title = clean_optional(input.title.as_deref());
    let description = clean_optional(input.description.as_deref());
    let visual_theme = clean_optional(input.visual_theme.as_deref());
    let design_scheme = clean_optional(input.design_scheme.as_deref());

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
        let _set = image_sets::get(conn, set_id)?;
        let tx = conn.unchecked_transaction()?;
        image_sets::update_details(
            &tx,
            set_id,
            title.as_deref(),
            description.as_deref(),
            visual_theme.as_deref(),
            design_scheme.as_deref(),
        )?;

        let mut tag_ids: Vec<String> = Vec::with_capacity(normalized_names.len());
        for (display, _normalized) in &normalized_names {
            let tag = match tags::find_by_name(&tx, display)? {
                Some(existing) => existing,
                None => tags::create(&tx, display)?,
            };
            tag_ids.push(tag.id);
        }
        image_sets::set_tags_with_conn(&tx, set_id, &tag_ids)?;
        let details = details_with_conn(&tx, set_id)?;
        tx.commit()?;
        Ok(details)
    })
}

pub fn rename_image_set(db: &Database, set_id: &str, title: &str) -> Result<ImageSetDetails> {
    db.with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        image_sets::set_title(&tx, set_id, title)?;
        let details = details_with_conn(&tx, set_id)?;
        tx.commit()?;
        Ok(details)
    })
}

pub fn set_image_set_cover(
    db: &Database,
    set_id: &str,
    image_id: &str,
) -> Result<ImageSetDetails> {
    db.with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        image_sets::set_cover(&tx, set_id, image_id)?;
        let details = details_with_conn(&tx, set_id)?;
        tx.commit()?;
        Ok(details)
    })
}

pub fn reorder_image_set(
    db: &Database,
    set_id: &str,
    image_ids: &[String],
) -> Result<ImageSetDetails> {
    db.with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        let _set = image_sets::get(&tx, set_id)?;
        image_sets::reorder(&tx, set_id, image_ids)?;
        let details = details_with_conn(&tx, set_id)?;
        tx.commit()?;
        Ok(details)
    })
}

/// Clear shared set user metadata from an image that is leaving a set while
/// preserving its technical metadata, palette and EXIF.
fn clear_detached_image_metadata(conn: &Connection, image_id: &str) -> Result<()> {
    conn.execute(
        "UPDATE images
         SET title = NULL, description = NULL, is_favorite = 0,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?1",
        params![image_id],
    )?;
    let existing_meta = match metadata::get(conn, image_id) {
        Ok(meta) => Some(meta),
        Err(AppError::NotFound(_)) => None,
        Err(err) => return Err(err),
    };
    if let Some(meta) = existing_meta {
        metadata::update_with_conn(
            conn,
            image_id,
            &ImageMetadataInput {
                tone: meta.tone,
                dominant_color: meta.dominant_color,
                visual_theme: None,
                design_scheme: None,
                exif_json: meta.exif_json,
            },
        )?;
    }
    tags::set_for_image_with_conn(conn, image_id, &[])?;
    Ok(())
}

/// Transfer shared set metadata to the remaining image when a two-image set
/// dissolves into a single-image entry.
fn inherit_set_metadata(conn: &Connection, set_id: &str, image_id: &str) -> Result<()> {
    let set = image_sets::get(conn, set_id)?;
    conn.execute(
        "UPDATE images
         SET title = ?1, description = ?2, is_favorite = ?3,
             collection_id = ?4, folder_id = ?5,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?6",
        params![
            set.title,
            set.description,
            if set.is_favorite { 1 } else { 0 },
            set.collection_id,
            set.folder_id,
            image_id
        ],
    )?;
    let existing_meta = match metadata::get(conn, image_id) {
        Ok(meta) => Some(meta),
        Err(AppError::NotFound(_)) => None,
        Err(err) => return Err(err),
    };
    let meta_input = match &existing_meta {
        Some(meta) => ImageMetadataInput {
            tone: meta.tone,
            dominant_color: meta.dominant_color.clone(),
            visual_theme: set.visual_theme.clone(),
            design_scheme: set.design_scheme.clone(),
            exif_json: meta.exif_json.clone(),
        },
        None => ImageMetadataInput {
            tone: Tone::Unknown,
            dominant_color: None,
            visual_theme: set.visual_theme.clone(),
            design_scheme: set.design_scheme.clone(),
            exif_json: None,
        },
    };
    if existing_meta.is_some() {
        metadata::update_with_conn(conn, image_id, &meta_input)?;
    } else {
        metadata::create(conn, image_id, &meta_input)?;
    }
    let tag_ids = image_sets::list_tag_ids(conn, set_id)?;
    tags::set_for_image_with_conn(conn, image_id, &tag_ids)?;
    Ok(())
}

/// Remove one image from a set without deleting any managed files. The
/// removed image stays in the library as a standalone single-image entry. If
/// only one image remains, the set is dissolved into a single-image entry that
/// inherits the shared set metadata. Returns `None` when the set no longer
/// exists afterwards.
pub fn remove_image_from_set(
    db: &Database,
    set_id: &str,
    image_id: &str,
) -> Result<Option<ImageSetDetails>> {
    db.with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        let set = image_sets::get(&tx, set_id)?;
        let members = image_sets::list_member_ids(&tx, set_id)?;
        if !members.iter().any(|member| member == image_id) {
            return Err(AppError::NotFound(format!(
                "image {image_id} in set {set_id}"
            )));
        }

        if members.len() <= 2 {
            let remaining = members
                .iter()
                .find(|member| member.as_str() != image_id)
                .cloned();
            if let Some(remaining_id) = remaining {
                inherit_set_metadata(&tx, set_id, &remaining_id)?;
            }
            clear_detached_image_metadata(&tx, image_id)?;
            image_sets::delete(&tx, set_id)?;
            tx.commit()?;
            return Ok(None);
        }

        image_sets::remove_member(&tx, set_id, image_id)?;
        image_sets::compact_positions(&tx, set_id)?;
        if set.cover_image_id == image_id {
            let remaining = image_sets::list_member_ids(&tx, set_id)?;
            if let Some(first) = remaining.first() {
                image_sets::set_cover(&tx, set_id, first)?;
            }
        }
        clear_detached_image_metadata(&tx, image_id)?;
        image_sets::touch(&tx, set_id)?;
        let details = details_with_conn(&tx, set_id)?;
        tx.commit()?;
        Ok(Some(details))
    })
}

/// Delete an image set and every member image with safe filesystem staging.
/// Managed files are moved to `tmp/` first, then the set and image rows are
/// deleted in one transaction; if the database delete fails all files are
/// restored. Original source files outside OmaMuse are never touched.
pub fn delete_image_set(
    db: &Database,
    storage: &dyn StorageProvider,
    set_id: &str,
) -> Result<()> {
    let (_set, member_images) = db.with_conn(|conn| {
        let set = image_sets::get(conn, set_id)?;
        let member_ids = image_sets::list_member_ids(conn, set_id)?;
        let mut member_images = Vec::with_capacity(member_ids.len());
        for id in member_ids {
            member_images.push(images::get(conn, &id)?);
        }
        Ok((set, member_images))
    })?;

    let mut staged_all: Vec<(PathBuf, PathBuf)> = Vec::new();
    for image in &member_images {
        match image_service::stage_image_files(storage, image) {
            Ok(mut staged) => staged_all.append(&mut staged),
            Err(err) => {
                image_service::restore_staged_files(&staged_all);
                return Err(err);
            }
        }
    }

    let db_result = db.with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        image_sets::delete(&tx, set_id)?;
        for image in &member_images {
            images::delete(&tx, &image.id)?;
        }
        tx.commit()?;
        Ok(())
    });

    match db_result {
        Ok(()) => {
            image_service::remove_staged_files(&staged_all);
            Ok(())
        }
        Err(err) => {
            image_service::restore_staged_files(&staged_all);
            Err(err)
        }
    }
}

pub fn set_image_set_favorite(
    db: &Database,
    set_id: &str,
    favorite: bool,
) -> Result<GalleryImage> {
    db.with_conn(|conn| {
        image_sets::set_favorite(conn, set_id, favorite)?;
        images::get_gallery(conn, set_id)
    })
}

pub fn move_image_set(
    db: &Database,
    set_id: &str,
    collection_id: &str,
    folder_id: Option<&str>,
) -> Result<GalleryImage> {
    db.with_conn(|conn| {
        let _set = image_sets::get(conn, set_id)?;
        collections::get(conn, collection_id)?;
        if let Some(folder_id) = folder_id {
            let folder = folders::get(conn, folder_id)?;
            if folder.collection_id != collection_id {
                return Err(AppError::InvalidInput(
                    "folder belongs to a different collection than the destination".to_string(),
                ));
            }
        }
        let tx = conn.unchecked_transaction()?;
        image_sets::move_set(&tx, set_id, collection_id, folder_id)?;
        tx.commit()?;
        images::get_gallery(conn, set_id)
    })
}
