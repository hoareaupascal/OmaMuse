use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::database::validation::require_non_empty;
use crate::error::{AppError, Result};
use crate::models::{ImageSet, NewImageSet, Tag};

const COLUMNS: &str = "id, collection_id, folder_id, title, description, visual_theme, \
design_scheme, is_favorite, cover_image_id, created_at, updated_at";

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ImageSet> {
    Ok(ImageSet {
        id: row.get(0)?,
        collection_id: row.get(1)?,
        folder_id: row.get(2)?,
        title: row.get(3)?,
        description: row.get(4)?,
        visual_theme: row.get(5)?,
        design_scheme: row.get(6)?,
        is_favorite: row.get::<_, i64>(7)? != 0,
        cover_image_id: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}

fn clean_text(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

pub fn create(conn: &Connection, input: &NewImageSet) -> Result<ImageSet> {
    let id = Uuid::new_v4().to_string();
    create_with_id(conn, &id, input)
}

pub fn create_with_id(conn: &Connection, id: &str, input: &NewImageSet) -> Result<ImageSet> {
    Uuid::parse_str(id)
        .map_err(|_| AppError::InvalidInput(format!("invalid image set id: {id}")))?;
    let title = clean_text(input.title.as_deref());
    let description = clean_text(input.description.as_deref());
    let visual_theme = clean_text(input.visual_theme.as_deref());
    let design_scheme = clean_text(input.design_scheme.as_deref());
    conn.execute(
        "INSERT INTO image_sets (
             id, collection_id, folder_id, title, description, visual_theme,
             design_scheme, is_favorite, cover_image_id, created_at, updated_at
         )
         VALUES (
             ?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8,
             strftime('%Y-%m-%dT%H:%M:%fZ','now'),
             strftime('%Y-%m-%dT%H:%M:%fZ','now')
         )",
        params![
            id,
            input.collection_id,
            input.folder_id,
            title,
            description,
            visual_theme,
            design_scheme,
            input.cover_image_id,
        ],
    )?;
    get(conn, id)
}

pub fn get(conn: &Connection, id: &str) -> Result<ImageSet> {
    let sql = format!("SELECT {COLUMNS} FROM image_sets WHERE id = ?1");
    conn.query_row(&sql, params![id], map_row)
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("image set {id}")))
}

pub fn find_set_for_image(conn: &Connection, image_id: &str) -> Result<Option<String>> {
    conn.query_row(
        "SELECT set_id FROM image_set_members WHERE image_id = ?1",
        params![image_id],
        |row| row.get(0),
    )
    .optional()
    .map_err(AppError::from)
}

/// Ordered member image IDs (cover is independent from member order).
pub fn list_member_ids(conn: &Connection, set_id: &str) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT image_id FROM image_set_members
         WHERE set_id = ?1
         ORDER BY position ASC, added_at ASC, image_id ASC",
    )?;
    let rows = statement.query_map(params![set_id], |row| row.get::<_, String>(0))?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

pub fn member_count(conn: &Connection, set_id: &str) -> Result<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM image_set_members WHERE set_id = ?1",
        params![set_id],
        |row| row.get(0),
    )
    .map_err(AppError::from)
}

pub fn add_member(conn: &Connection, set_id: &str, image_id: &str, position: i64) -> Result<()> {
    if position < 0 {
        return Err(AppError::InvalidInput(
            "image set position must not be negative".to_string(),
        ));
    }
    conn.execute(
        "INSERT INTO image_set_members (set_id, image_id, position, added_at)
         VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
        params![set_id, image_id, position],
    )?;
    Ok(())
}

pub fn remove_member(conn: &Connection, set_id: &str, image_id: &str) -> Result<()> {
    let removed = conn.execute(
        "DELETE FROM image_set_members WHERE set_id = ?1 AND image_id = ?2",
        params![set_id, image_id],
    )?;
    if removed == 0 {
        return Err(AppError::NotFound(format!(
            "image {image_id} in set {set_id}"
        )));
    }
    Ok(())
}

/// Rewrite positions to the provided order, which must contain the exact
/// current member set. Caller owns the transaction.
pub fn reorder(conn: &Connection, set_id: &str, image_ids: &[String]) -> Result<()> {
    let current = list_member_ids(conn, set_id)?;
    if current.len() != image_ids.len() {
        return Err(AppError::InvalidInput(
            "image order must include every image in the set exactly once".to_string(),
        ));
    }
    let mut sorted_current = current.clone();
    let mut sorted_next = image_ids.to_vec();
    sorted_current.sort();
    sorted_next.sort();
    if sorted_current != sorted_next {
        return Err(AppError::InvalidInput(
            "image order must include every image in the set exactly once".to_string(),
        ));
    }
    // Move through temporary high positions so the UNIQUE(set_id, position)
    // constraint cannot collide while rewriting (positions must stay >= 0).
    for (index, image_id) in current.iter().enumerate() {
        conn.execute(
            "UPDATE image_set_members SET position = ?1 WHERE set_id = ?2 AND image_id = ?3",
            params![1_000_000 + index as i64, set_id, image_id],
        )?;
    }
    for (index, image_id) in image_ids.iter().enumerate() {
        conn.execute(
            "UPDATE image_set_members SET position = ?1 WHERE set_id = ?2 AND image_id = ?3",
            params![index as i64, set_id, image_id],
        )?;
    }
    touch(conn, set_id)?;
    Ok(())
}

/// Normalize positions in current display order after a member is removed.
pub fn compact_positions(conn: &Connection, set_id: &str) -> Result<()> {
    let ids = list_member_ids(conn, set_id)?;
    for (index, image_id) in ids.iter().enumerate() {
        conn.execute(
            "UPDATE image_set_members SET position = ?1 WHERE set_id = ?2 AND image_id = ?3",
            params![1_000_000 + index as i64, set_id, image_id],
        )?;
    }
    for (index, image_id) in ids.iter().enumerate() {
        conn.execute(
            "UPDATE image_set_members SET position = ?1 WHERE set_id = ?2 AND image_id = ?3",
            params![index as i64, set_id, image_id],
        )?;
    }
    Ok(())
}

pub fn update_details(
    conn: &Connection,
    set_id: &str,
    title: Option<&str>,
    description: Option<&str>,
    visual_theme: Option<&str>,
    design_scheme: Option<&str>,
) -> Result<ImageSet> {
    let title = clean_text(title);
    let description = clean_text(description);
    let visual_theme = clean_text(visual_theme);
    let design_scheme = clean_text(design_scheme);
    let changed = conn.execute(
        "UPDATE image_sets
         SET title = ?1, description = ?2, visual_theme = ?3, design_scheme = ?4,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?5",
        params![title, description, visual_theme, design_scheme, set_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("image set {set_id}")));
    }
    get(conn, set_id)
}

pub fn set_title(conn: &Connection, set_id: &str, title: &str) -> Result<ImageSet> {
    let title = require_non_empty(title, "set title")?;
    let changed = conn.execute(
        "UPDATE image_sets
         SET title = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?2",
        params![title, set_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("image set {set_id}")));
    }
    get(conn, set_id)
}

pub fn set_favorite(conn: &Connection, set_id: &str, favorite: bool) -> Result<ImageSet> {
    let changed = conn.execute(
        "UPDATE image_sets
         SET is_favorite = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?2",
        params![if favorite { 1 } else { 0 }, set_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("image set {set_id}")));
    }
    get(conn, set_id)
}

pub fn set_cover(conn: &Connection, set_id: &str, image_id: &str) -> Result<ImageSet> {
    let is_member: i64 = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM image_set_members WHERE set_id = ?1 AND image_id = ?2)",
        params![set_id, image_id],
        |row| row.get(0),
    )?;
    if is_member == 0 {
        return Err(AppError::InvalidInput(
            "cover image must belong to the set".to_string(),
        ));
    }
    let changed = conn.execute(
        "UPDATE image_sets
         SET cover_image_id = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?2",
        params![image_id, set_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("image set {set_id}")));
    }
    get(conn, set_id)
}

pub fn touch(conn: &Connection, set_id: &str) -> Result<()> {
    let changed = conn.execute(
        "UPDATE image_sets
         SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?1",
        params![set_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("image set {set_id}")));
    }
    Ok(())
}

/// Update the set's location and keep member image rows in sync so existing
/// collection/folder counts and constraints stay consistent.
pub fn move_set(
    conn: &Connection,
    set_id: &str,
    collection_id: &str,
    folder_id: Option<&str>,
) -> Result<ImageSet> {
    let _existing = get(conn, set_id)?;
    let changed = conn.execute(
        "UPDATE image_sets
         SET collection_id = ?1, folder_id = ?2,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?3",
        params![collection_id, folder_id, set_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("image set {set_id}")));
    }
    let member_ids = list_member_ids(conn, set_id)?;
    for image_id in member_ids {
        conn.execute(
            "UPDATE images
             SET collection_id = ?1, folder_id = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
             WHERE id = ?3",
            params![collection_id, folder_id, image_id],
        )?;
    }
    get(conn, set_id)
}

/// Delete only the set row. Membership and set-tag links cascade; member image
/// rows and managed files are untouched. Callers that delete images must do so
/// explicitly after deleting the set (cover FK is RESTRICT).
pub fn delete(conn: &Connection, set_id: &str) -> Result<ImageSet> {
    let set = get(conn, set_id)?;
    conn.execute("DELETE FROM image_sets WHERE id = ?1", params![set_id])?;
    Ok(set)
}

fn map_tag_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Tag> {
    Ok(Tag {
        id: row.get(0)?,
        name: row.get(1)?,
        name_normalized: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

pub fn list_tags(conn: &Connection, set_id: &str) -> Result<Vec<Tag>> {
    let mut statement = conn.prepare(
        "SELECT t.id, t.name, t.name_normalized, t.created_at, t.updated_at
         FROM tags t
         JOIN image_set_tags st ON st.tag_id = t.id
         WHERE st.set_id = ?1
         ORDER BY t.name_normalized ASC",
    )?;
    let rows = statement.query_map(params![set_id], map_tag_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

pub fn list_tag_ids(conn: &Connection, set_id: &str) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT tag_id FROM image_set_tags WHERE set_id = ?1 ORDER BY tag_id ASC",
    )?;
    let rows = statement.query_map(params![set_id], |row| row.get::<_, String>(0))?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

pub fn set_tags_with_conn(conn: &Connection, set_id: &str, tag_ids: &[String]) -> Result<Vec<Tag>> {
    let exists: i64 = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM image_sets WHERE id = ?1)",
        params![set_id],
        |row| row.get(0),
    )?;
    if exists == 0 {
        return Err(AppError::NotFound(format!("image set {set_id}")));
    }
    conn.execute(
        "DELETE FROM image_set_tags WHERE set_id = ?1",
        params![set_id],
    )?;
    for tag_id in tag_ids {
        conn.execute(
            "INSERT OR IGNORE INTO image_set_tags (set_id, tag_id, created_at)
             VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
            params![set_id, tag_id],
        )?;
    }
    list_tags(conn, set_id)
}
