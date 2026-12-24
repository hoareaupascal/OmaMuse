use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::database::validation::require_non_empty;
use crate::error::{AppError, Result};
use crate::models::{Collection, CollectionSummary};

const COLUMNS: &str = "id, name, description, sort_order, created_at, updated_at";

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Collection> {
    Ok(Collection {
        id: row.get(0)?,
        name: row.get(1)?,
        description: row.get(2)?,
        sort_order: row.get(3)?,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
    })
}

fn clean_description(description: Option<&str>) -> Option<&str> {
    description.map(str::trim).filter(|value| !value.is_empty())
}

pub fn create(conn: &Connection, name: &str, description: Option<&str>) -> Result<Collection> {
    let name = require_non_empty(name, "collection name")?;
    let description = clean_description(description);
    let id = Uuid::new_v4().to_string();
    let sort_order: i64 = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM collections",
        [],
        |row| row.get(0),
    )?;
    conn.execute(
        "INSERT INTO collections (id, name, description, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4,
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'),
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
        params![id, name, description, sort_order],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Collection> {
    let sql = format!("SELECT {COLUMNS} FROM collections WHERE id = ?1");
    conn.query_row(&sql, params![id], map_row)
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("collection {id}")))
}

pub fn list(conn: &Connection) -> Result<Vec<Collection>> {
    let sql = format!(
        "SELECT {COLUMNS} FROM collections
         ORDER BY sort_order ASC, name COLLATE NOCASE ASC, created_at ASC"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

fn map_summary_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CollectionSummary> {
    Ok(CollectionSummary {
        id: row.get(0)?,
        name: row.get(1)?,
        description: row.get(2)?,
        sort_order: row.get(3)?,
        image_count: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

/// Collections with their total image counts (all folders included), in
/// explorer display order.
pub fn list_summaries(conn: &Connection) -> Result<Vec<CollectionSummary>> {
    let mut statement = conn.prepare(
        "SELECT c.id, c.name, c.description, c.sort_order,
                (SELECT COUNT(*) FROM images i WHERE i.collection_id = c.id) AS image_count,
                c.created_at, c.updated_at
         FROM collections c
         ORDER BY c.sort_order ASC, c.name COLLATE NOCASE ASC, c.created_at ASC",
    )?;
    let rows = statement.query_map([], map_summary_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

pub fn get_summary(conn: &Connection, id: &str) -> Result<CollectionSummary> {
    conn.query_row(
        "SELECT c.id, c.name, c.description, c.sort_order,
                (SELECT COUNT(*) FROM images i WHERE i.collection_id = c.id) AS image_count,
                c.created_at, c.updated_at
         FROM collections c WHERE c.id = ?1",
        params![id],
        map_summary_row,
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound(format!("collection {id}")))
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: &str,
    description: Option<&str>,
) -> Result<Collection> {
    let name = require_non_empty(name, "collection name")?;
    let description = clean_description(description);
    let changed = conn.execute(
        "UPDATE collections
         SET name = ?1, description = ?2,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?3",
        params![name, description, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("collection {id}")));
    }
    get(conn, id)
}

pub fn set_sort_order(conn: &Connection, id: &str, sort_order: i64) -> Result<Collection> {
    let changed = conn.execute(
        "UPDATE collections
         SET sort_order = ?1,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?2",
        params![sort_order, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("collection {id}")));
    }
    get(conn, id)
}

/// Delete an empty collection. Non-empty collections are refused by the
/// `ON DELETE RESTRICT` foreign keys; callers must move or delete contents
/// explicitly first. Original image files are never touched here.
pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    let changed = conn.execute("DELETE FROM collections WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("collection {id}")));
    }
    Ok(())
}
