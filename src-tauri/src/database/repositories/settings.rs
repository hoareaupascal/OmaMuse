use rusqlite::{params, Connection, OptionalExtension};

use crate::database::validation::require_non_empty;
use crate::error::{AppError, Result};
use crate::models::Setting;

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Setting> {
    Ok(Setting {
        key: row.get(0)?,
        value: row.get(1)?,
        updated_at: row.get(2)?,
    })
}

pub fn get(conn: &Connection, key: &str) -> Result<Option<Setting>> {
    conn.query_row(
        "SELECT key, value, updated_at FROM app_settings WHERE key = ?1",
        params![key],
        map_row,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn set(conn: &Connection, key: &str, value: &str) -> Result<Setting> {
    let key = require_non_empty(key, "setting key")?;
    conn.execute(
        "INSERT INTO app_settings (key, value, updated_at)
         VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ','now'))
         ON CONFLICT(key) DO UPDATE SET
             value = excluded.value,
             updated_at = excluded.updated_at",
        params![key, value],
    )?;
    get(conn, &key)?.ok_or_else(|| AppError::NotFound(format!("setting {key}")))
}

pub fn list(conn: &Connection) -> Result<Vec<Setting>> {
    let mut statement = conn.prepare(
        "SELECT key, value, updated_at FROM app_settings ORDER BY key ASC",
    )?;
    let rows = statement.query_map([], map_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

pub fn delete(conn: &Connection, key: &str) -> Result<bool> {
    let removed = conn.execute("DELETE FROM app_settings WHERE key = ?1", params![key])?;
    Ok(removed > 0)
}
