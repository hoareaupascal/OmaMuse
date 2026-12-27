use crate::database::repositories::{collections, folders, image_sets, images, tags};
use crate::database::Database;
use crate::error::{AppError, Result};
use crate::models::{
    CollectionSummary, FilterFacets, FolderDeleteSummary, FolderSummary, GalleryImage, GalleryPage,
    GalleryQuery, TagListEntry,
};

pub fn list_collections(db: &Database) -> Result<Vec<CollectionSummary>> {
    db.with_conn(|conn| collections::list_summaries(conn))
}

pub fn create_collection(db: &Database, name: &str) -> Result<CollectionSummary> {
    db.with_conn(|conn| {
        let created = collections::create(conn, name, None)?;
        collections::get_summary(conn, &created.id)
    })
}

pub fn rename_collection(db: &Database, id: &str, name: &str) -> Result<CollectionSummary> {
    db.with_conn(|conn| {
        let existing = collections::get(conn, id)?;
        collections::update(conn, id, name, existing.description.as_deref())?;
        collections::get_summary(conn, id)
    })
}

/// Move a collection one position up (`direction < 0`) or down
/// (`direction > 0`) in the explorer order, normalizing sort_order values.
pub fn move_collection(
    db: &Database,
    id: &str,
    direction: i64,
) -> Result<Vec<CollectionSummary>> {
    if direction == 0 {
        return Err(AppError::InvalidInput(
            "direction must be -1 (up) or 1 (down)".to_string(),
        ));
    }
    db.with_conn(|conn| {
        let ordered = collections::list(conn)?;
        let index = ordered
            .iter()
            .position(|collection| collection.id == id)
            .ok_or_else(|| AppError::NotFound(format!("collection {id}")))?;
        let target = if direction < 0 {
            index.checked_sub(1)
        } else if index + 1 < ordered.len() {
            Some(index + 1)
        } else {
            None
        };
        if let Some(target) = target {
            let mut ids: Vec<String> = ordered.iter().map(|collection| collection.id.clone()).collect();
            ids.swap(index, target);
            let tx = conn.unchecked_transaction()?;
            for (position, collection_id) in ids.iter().enumerate() {
                collections::set_sort_order(&tx, collection_id, position as i64)?;
            }
            tx.commit()?;
        }
        collections::list_summaries(conn)
    })
}

/// Delete a collection only when it is empty. Non-empty collections are
/// refused with a clear conflict error; images and originals are never removed.
pub fn delete_collection(db: &Database, id: &str) -> Result<()> {
    db.with_conn(|conn| {
        let summary = collections::get_summary(conn, id)?;
        let has_folders = !folders::list_by_collection(conn, id)?.is_empty();
        if summary.image_count > 0 || has_folders {
            return Err(AppError::Conflict(
                "Collection is not empty. Move or delete its images and folders first.".to_string(),
            ));
        }
        collections::delete(conn, id)
    })
}

pub fn list_folders(db: &Database, collection_id: &str) -> Result<Vec<FolderSummary>> {
    db.with_conn(|conn| {
        collections::get(conn, collection_id)?;
        folders::list_summaries(conn, collection_id)
    })
}

pub fn create_folder(
    db: &Database,
    collection_id: &str,
    parent_id: Option<&str>,
    name: &str,
) -> Result<FolderSummary> {
    db.with_conn(|conn| {
        let created = folders::create(conn, collection_id, parent_id, name)?;
        folders::get_summary(conn, &created.id)
    })
}

pub fn rename_folder(db: &Database, id: &str, name: &str) -> Result<FolderSummary> {
    db.with_conn(|conn| {
        folders::update_name(conn, id, name)?;
        folders::get_summary(conn, id)
    })
}

pub fn move_folder(db: &Database, id: &str, parent_id: Option<&str>) -> Result<FolderSummary> {
    db.with_conn(|conn| {
        let moved = folders::move_folder(conn, id, parent_id)?;
        folders::get_summary(conn, &moved.id)
    })
}

/// Delete a folder safely: its images move to the collection root and its
/// child folders are reparented; original images are never deleted.
pub fn delete_folder(db: &Database, id: &str) -> Result<FolderDeleteSummary> {
    db.with_conn(|conn| folders::delete(conn, id))
}

pub fn list_gallery_images(db: &Database, query: &GalleryQuery) -> Result<GalleryPage> {
    db.with_conn(|conn| images::list_gallery(conn, query))
}

pub fn get_filter_facets(db: &Database) -> Result<FilterFacets> {
    db.with_conn(|conn| images::filter_facets(conn))
}

pub fn list_tags(db: &Database) -> Result<Vec<TagListEntry>> {
    db.with_conn(|conn| tags::list_with_counts(conn))
}

pub fn create_tag(db: &Database, name: &str) -> Result<TagListEntry> {
    db.with_conn(|conn| {
        let created = tags::create(conn, name)?;
        Ok(TagListEntry {
            id: created.id,
            name: created.name,
            image_count: 0,
        })
    })
}

pub fn rename_tag(db: &Database, id: &str, name: &str) -> Result<TagListEntry> {
    db.with_conn(|conn| {
        let updated = tags::rename(conn, id, name)?;
        let image_count = tags::image_count_for_tag(conn, &updated.id)?;
        Ok(TagListEntry {
            id: updated.id,
            name: updated.name,
            image_count,
        })
    })
}

/// Delete a tag and its image associations. Images themselves are untouched.
pub fn delete_tag(db: &Database, id: &str) -> Result<()> {
    db.with_conn(|conn| tags::delete(conn, id))
}

pub fn set_image_favorite(
    db: &Database,
    id: &str,
    favorite: bool,
) -> Result<GalleryImage> {
    db.with_conn(|conn| {
        if image_sets::find_set_for_image(conn, id)?.is_some() {
            return Err(AppError::Conflict(
                "Image belongs to an image set. Favorite the set instead.".to_string(),
            ));
        }
        images::set_favorite(conn, id, favorite)?;
        images::get_gallery(conn, id)
    })
}

pub fn move_image(
    db: &Database,
    id: &str,
    collection_id: &str,
    folder_id: Option<&str>,
) -> Result<GalleryImage> {
    db.with_conn(|conn| {
        if image_sets::find_set_for_image(conn, id)?.is_some() {
            return Err(AppError::Conflict(
                "Image belongs to an image set. Move the set instead.".to_string(),
            ));
        }
        images::move_image(conn, id, collection_id, folder_id)?;
        images::get_gallery(conn, id)
    })
}
