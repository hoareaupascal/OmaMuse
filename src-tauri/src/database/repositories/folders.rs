use std::collections::{HashMap, HashSet};

use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::database::validation::require_non_empty;
use crate::error::{AppError, Result};
use crate::models::{Folder, FolderDeleteSummary, FolderSummary};

const COLUMNS: &str = "id, collection_id, parent_id, name, sort_order, created_at, updated_at";

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Folder> {
    Ok(Folder {
        id: row.get(0)?,
        collection_id: row.get(1)?,
        parent_id: row.get(2)?,
        name: row.get(3)?,
        sort_order: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

pub fn create(
    conn: &Connection,
    collection_id: &str,
    parent_id: Option<&str>,
    name: &str,
) -> Result<Folder> {
    let name = require_non_empty(name, "folder name")?;

    if let Some(parent_id) = parent_id {
        let parent = get(conn, parent_id)?;
        if parent.collection_id != collection_id {
            return Err(AppError::InvalidInput(
                "parent folder belongs to a different collection".to_string(),
            ));
        }
    }

    let sort_order: i64 = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) + 1
         FROM folders
         WHERE collection_id = ?1 AND parent_id IS ?2",
        params![collection_id, parent_id],
        |row| row.get(0),
    )?;

    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO folders (id, collection_id, parent_id, name, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5,
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'),
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
        params![id, collection_id, parent_id, name, sort_order],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Folder> {
    let sql = format!("SELECT {COLUMNS} FROM folders WHERE id = ?1");
    conn.query_row(&sql, params![id], map_row)
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("folder {id}")))
}

pub fn list_by_collection(conn: &Connection, collection_id: &str) -> Result<Vec<Folder>> {
    let sql = format!(
        "SELECT {COLUMNS} FROM folders
         WHERE collection_id = ?1
         ORDER BY parent_id IS NOT NULL ASC, parent_id ASC, sort_order ASC, name COLLATE NOCASE ASC"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![collection_id], map_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

/// Folders in a collection with subtree image counts (the folder's own images
/// plus all descendants). Ordering matches `list_by_collection`.
pub fn list_summaries(conn: &Connection, collection_id: &str) -> Result<Vec<FolderSummary>> {
    let folders = list_by_collection(conn, collection_id)?;

    let mut direct_counts: HashMap<String, i64> = HashMap::new();
    {
        let mut statement = conn.prepare(
            "SELECT folder_id, COUNT(*)
             FROM images
             WHERE collection_id = ?1 AND folder_id IS NOT NULL
             GROUP BY folder_id",
        )?;
        let rows = statement.query_map(params![collection_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (folder_id, count) = row?;
            direct_counts.insert(folder_id, count);
        }
    }

    let mut children: HashMap<String, Vec<String>> = HashMap::new();
    for folder in &folders {
        if let Some(parent_id) = &folder.parent_id {
            children
                .entry(parent_id.clone())
                .or_default()
                .push(folder.id.clone());
        }
    }

    fn subtree_count(
        folder_id: &str,
        direct: &HashMap<String, i64>,
        children: &HashMap<String, Vec<String>>,
        memo: &mut HashMap<String, i64>,
        visiting: &mut HashSet<String>,
    ) -> i64 {
        if let Some(value) = memo.get(folder_id) {
            return *value;
        }
        if !visiting.insert(folder_id.to_string()) {
            return 0;
        }
        let mut total = *direct.get(folder_id).unwrap_or(&0);
        if let Some(kids) = children.get(folder_id) {
            for kid in kids {
                total += subtree_count(kid, direct, children, memo, visiting);
            }
        }
        visiting.remove(folder_id);
        memo.insert(folder_id.to_string(), total);
        total
    }

    let mut memo: HashMap<String, i64> = HashMap::new();
    let mut summaries = Vec::with_capacity(folders.len());
    for folder in folders {
        let mut visiting = HashSet::new();
        let image_count = subtree_count(&folder.id, &direct_counts, &children, &mut memo, &mut visiting);
        summaries.push(FolderSummary {
            id: folder.id,
            collection_id: folder.collection_id,
            parent_id: folder.parent_id,
            name: folder.name,
            sort_order: folder.sort_order,
            image_count,
            created_at: folder.created_at,
            updated_at: folder.updated_at,
        });
    }
    Ok(summaries)
}

pub fn get_summary(conn: &Connection, id: &str) -> Result<FolderSummary> {
    let folder = get(conn, id)?;
    list_summaries(conn, &folder.collection_id)?
        .into_iter()
        .find(|summary| summary.id == folder.id)
        .ok_or_else(|| AppError::NotFound(format!("folder {id}")))
}

pub fn update_name(conn: &Connection, id: &str, name: &str) -> Result<Folder> {
    let name = require_non_empty(name, "folder name")?;
    let changed = conn.execute(
        "UPDATE folders
         SET name = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?2",
        params![name, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("folder {id}")));
    }
    get(conn, id)
}

/// Move a folder under another parent in the same collection. Rejects
/// self-parenting and cycles by checking descendants inside the transaction.
pub fn move_folder(conn: &Connection, id: &str, new_parent_id: Option<&str>) -> Result<Folder> {
    let tx = conn.unchecked_transaction()?;
    let folder = get(&tx, id)?;

    if let Some(parent_id) = new_parent_id {
        if parent_id == id {
            return Err(AppError::InvalidInput(
                "folder cannot be its own parent".to_string(),
            ));
        }
        let parent = get(&tx, parent_id)?;
        if parent.collection_id != folder.collection_id {
            return Err(AppError::InvalidInput(
                "parent folder belongs to a different collection".to_string(),
            ));
        }
        let is_descendant: i64 = tx.query_row(
            "WITH RECURSIVE descendants(id) AS (
                 SELECT id FROM folders WHERE parent_id = ?1
                 UNION ALL
                 SELECT f.id FROM folders f JOIN descendants d ON f.parent_id = d.id
             )
             SELECT EXISTS(SELECT 1 FROM descendants WHERE id = ?2)",
            params![id, parent_id],
            |row| row.get(0),
        )?;
        if is_descendant != 0 {
            return Err(AppError::InvalidInput(
                "cannot move a folder into its own descendant".to_string(),
            ));
        }
    }

    tx.execute(
        "UPDATE folders
         SET parent_id = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?2",
        params![new_parent_id, id],
    )?;
    let updated = get(&tx, id)?;
    tx.commit()?;
    Ok(updated)
}

/// Safely delete a folder:
/// - images in the folder move to the collection root (`folder_id = NULL`);
/// - child folders are reparented to the deleted folder's parent;
/// - only the folder row itself is deleted.
pub fn delete(conn: &Connection, id: &str) -> Result<FolderDeleteSummary> {
    let tx = conn.unchecked_transaction()?;
    let folder = get(&tx, id)?;

    let moved_images = tx.execute(
        "UPDATE images
         SET folder_id = NULL, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE folder_id = ?1",
        params![id],
    )? as u64;

    // Sets live in the same collection/folder hierarchy as images; keep them
    // aligned when a folder is deleted without deleting the sets.
    tx.execute(
        "UPDATE image_sets
         SET folder_id = NULL, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE folder_id = ?1",
        params![id],
    )?;

    let reparented_folders = tx.execute(
        "UPDATE folders
         SET parent_id = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE parent_id = ?2",
        params![folder.parent_id, id],
    )? as u64;

    tx.execute("DELETE FROM folders WHERE id = ?1", params![id])?;
    tx.commit()?;
    Ok(FolderDeleteSummary {
        moved_images,
        reparented_folders,
    })
}
