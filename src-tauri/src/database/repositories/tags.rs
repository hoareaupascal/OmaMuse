use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::database::validation::normalize_tag_name;
use crate::error::{AppError, Result};
use crate::models::{Tag, TagListEntry};

const COLUMNS: &str = "id, name, name_normalized, created_at, updated_at";

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Tag> {
    Ok(Tag {
        id: row.get(0)?,
        name: row.get(1)?,
        name_normalized: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

pub fn create(conn: &Connection, name: &str) -> Result<Tag> {
    let (display, normalized) = normalize_tag_name(name)?;
    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO tags (id, name, name_normalized, created_at, updated_at)
         VALUES (?1, ?2, ?3,
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'),
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
        params![id, display, normalized],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Tag> {
    let sql = format!("SELECT {COLUMNS} FROM tags WHERE id = ?1");
    conn.query_row(&sql, params![id], map_row)
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("tag {id}")))
}

pub fn find_by_name(conn: &Connection, name: &str) -> Result<Option<Tag>> {
    let Ok((_, normalized)) = normalize_tag_name(name) else {
        return Ok(None);
    };
    let sql = format!("SELECT {COLUMNS} FROM tags WHERE name_normalized = ?1");
    conn.query_row(&sql, params![normalized], map_row)
        .optional()
        .map_err(AppError::from)
}

pub fn list(conn: &Connection) -> Result<Vec<Tag>> {
    let sql = format!("SELECT {COLUMNS} FROM tags ORDER BY name_normalized ASC");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

/// Tags with the number of images currently associated with each.
pub fn list_with_counts(conn: &Connection) -> Result<Vec<TagListEntry>> {
    let mut statement = conn.prepare(
        "SELECT t.id, t.name,
                (SELECT COUNT(*) FROM image_tags it WHERE it.tag_id = t.id)
                + (SELECT COUNT(*) FROM image_set_tags st WHERE st.tag_id = t.id) AS image_count
         FROM tags t
         ORDER BY t.name_normalized ASC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(TagListEntry {
            id: row.get(0)?,
            name: row.get(1)?,
            image_count: row.get(2)?,
        })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

pub fn image_count_for_tag(conn: &Connection, id: &str) -> Result<i64> {
    conn.query_row(
        "SELECT (SELECT COUNT(*) FROM image_tags WHERE tag_id = ?1)
              + (SELECT COUNT(*) FROM image_set_tags WHERE tag_id = ?1)",
        params![id],
        |row| row.get(0),
    )
    .map_err(AppError::from)
}

pub fn rename(conn: &Connection, id: &str, new_name: &str) -> Result<Tag> {
    let (display, normalized) = normalize_tag_name(new_name)?;
    let changed = conn.execute(
        "UPDATE tags
         SET name = ?1, name_normalized = ?2,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?3",
        params![display, normalized, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("tag {id}")));
    }
    get(conn, id)
}

/// Delete a tag. Image-tag links cascade; images themselves are untouched.
pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    let changed = conn.execute("DELETE FROM tags WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("tag {id}")));
    }
    Ok(())
}

/// Attach a tag to an image. Returns `true` when a new link was created and
/// `false` when the association already existed.
pub fn attach(conn: &Connection, image_id: &str, tag_id: &str) -> Result<bool> {
    let inserted = conn.execute(
        "INSERT OR IGNORE INTO image_tags (image_id, tag_id, created_at)
         VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
        params![image_id, tag_id],
    )?;
    Ok(inserted > 0)
}

pub fn detach(conn: &Connection, image_id: &str, tag_id: &str) -> Result<bool> {
    let removed = conn.execute(
        "DELETE FROM image_tags WHERE image_id = ?1 AND tag_id = ?2",
        params![image_id, tag_id],
    )?;
    Ok(removed > 0)
}

pub fn list_for_image(conn: &Connection, image_id: &str) -> Result<Vec<Tag>> {
    let mut statement = conn.prepare(
        "SELECT t.id, t.name, t.name_normalized, t.created_at, t.updated_at
         FROM tags t
         JOIN image_tags it ON it.tag_id = t.id
         WHERE it.image_id = ?1
         ORDER BY t.name_normalized ASC",
    )?;
    let rows = statement.query_map(params![image_id], map_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

/// Replace an image's tag set atomically. Unknown image/tag IDs fail and roll
/// back the whole change.
pub fn set_for_image(conn: &Connection, image_id: &str, tag_ids: &[String]) -> Result<Vec<Tag>> {
    let tx = conn.unchecked_transaction()?;
    let tags = set_for_image_with_conn(&tx, image_id, tag_ids)?;
    tx.commit()?;
    Ok(tags)
}

/// Non-transactional tag replacement for callers that own a transaction.
pub(crate) fn set_for_image_with_conn(
    conn: &Connection,
    image_id: &str,
    tag_ids: &[String],
) -> Result<Vec<Tag>> {
    let image_exists: i64 = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM images WHERE id = ?1)",
        params![image_id],
        |row| row.get(0),
    )?;
    if image_exists == 0 {
        return Err(AppError::NotFound(format!("image {image_id}")));
    }
    conn.execute("DELETE FROM image_tags WHERE image_id = ?1", params![image_id])?;
    for tag_id in tag_ids {
        conn.execute(
            "INSERT OR IGNORE INTO image_tags (image_id, tag_id, created_at)
             VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
            params![image_id, tag_id],
        )?;
    }
    list_for_image(conn, image_id)
}
