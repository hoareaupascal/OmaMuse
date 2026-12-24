use rusqlite::{params, Connection};

use crate::database::validation::normalize_hex_color;
use crate::error::{AppError, Result};
use crate::models::PaletteColor;

pub const MAX_PALETTE_COLORS: usize = 16;

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PaletteColor> {
    Ok(PaletteColor {
        image_id: row.get(0)?,
        position: row.get(1)?,
        hex_color: row.get(2)?,
    })
}

pub fn get(conn: &Connection, image_id: &str) -> Result<Vec<PaletteColor>> {
    let mut statement = conn.prepare(
        "SELECT image_id, position, hex_color
         FROM color_palettes
         WHERE image_id = ?1
         ORDER BY position ASC",
    )?;
    let rows = statement.query_map(params![image_id], map_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

/// Replace an image's palette atomically. Colors are normalized to lowercase
/// `#rrggbb`, must be at most 16, and positions are assigned from 0 in order.
pub fn replace(
    conn: &Connection,
    image_id: &str,
    colors: &[String],
) -> Result<Vec<PaletteColor>> {
    let tx = conn.unchecked_transaction()?;
    let stored = replace_with_conn(&tx, image_id, colors)?;
    tx.commit()?;
    Ok(stored)
}

/// Non-transactional palette replacement for callers that already own a
/// transaction (such as the import pipeline).
pub(crate) fn replace_with_conn(
    conn: &Connection,
    image_id: &str,
    colors: &[String],
) -> Result<Vec<PaletteColor>> {
    if colors.len() > MAX_PALETTE_COLORS {
        return Err(AppError::InvalidInput(format!(
            "a palette may contain at most {MAX_PALETTE_COLORS} colors"
        )));
    }
    let mut normalized = Vec::with_capacity(colors.len());
    for color in colors {
        normalized.push(normalize_hex_color(color)?);
    }

    let image_exists: i64 = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM images WHERE id = ?1)",
        params![image_id],
        |row| row.get(0),
    )?;
    if image_exists == 0 {
        return Err(AppError::NotFound(format!("image {image_id}")));
    }
    conn.execute(
        "DELETE FROM color_palettes WHERE image_id = ?1",
        params![image_id],
    )?;
    for (index, hex_color) in normalized.iter().enumerate() {
        conn.execute(
            "INSERT INTO color_palettes (image_id, position, hex_color) VALUES (?1, ?2, ?3)",
            params![image_id, index as i64, hex_color],
        )?;
    }
    get(conn, image_id)
}

pub fn delete(conn: &Connection, image_id: &str) -> Result<usize> {
    let removed = conn.execute(
        "DELETE FROM color_palettes WHERE image_id = ?1",
        params![image_id],
    )?;
    Ok(removed)
}
