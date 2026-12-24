use std::str::FromStr;

use rusqlite::{params, Connection, OptionalExtension};

use crate::database::validation::normalize_hex_color;
use crate::error::{AppError, Result};
use crate::models::{ImageMetadata, ImageMetadataInput, Tone};

type RawMetadata = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
);

fn clean_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn clean_dominant_color(value: Option<&str>) -> Result<Option<String>> {
    match value {
        Some(color) => Ok(Some(normalize_hex_color(color)?)),
        None => Ok(None),
    }
}

pub fn get(conn: &Connection, image_id: &str) -> Result<ImageMetadata> {
    let raw: Option<RawMetadata> = conn
        .query_row(
            "SELECT image_id, tone, dominant_color, visual_theme, design_scheme, exif_json, metadata_updated_at
             FROM image_metadata WHERE image_id = ?1",
            params![image_id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                ))
            },
        )
        .optional()?;
    let raw = raw.ok_or_else(|| AppError::NotFound(format!("image metadata for {image_id}")))?;
    let tone = Tone::from_str(&raw.1)?;
    Ok(ImageMetadata {
        image_id: raw.0,
        tone,
        dominant_color: raw.2,
        visual_theme: raw.3,
        design_scheme: raw.4,
        exif_json: raw.5,
        metadata_updated_at: raw.6,
    })
}

pub fn create(
    conn: &Connection,
    image_id: &str,
    input: &ImageMetadataInput,
) -> Result<ImageMetadata> {
    let dominant_color = clean_dominant_color(input.dominant_color.as_deref())?;
    let visual_theme = clean_text(input.visual_theme.as_deref());
    let design_scheme = clean_text(input.design_scheme.as_deref());
    let exif_json = clean_text(input.exif_json.as_deref());
    conn.execute(
        "INSERT INTO image_metadata (
             image_id, tone, dominant_color, visual_theme, design_scheme, exif_json, metadata_updated_at
         )
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
        params![
            image_id,
            input.tone.as_str(),
            dominant_color,
            visual_theme,
            design_scheme,
            exif_json
        ],
    )?;
    get(conn, image_id)
}

pub fn update(
    conn: &Connection,
    image_id: &str,
    input: &ImageMetadataInput,
) -> Result<ImageMetadata> {
    let tx = conn.unchecked_transaction()?;
    let updated = update_with_conn(&tx, image_id, input)?;
    tx.commit()?;
    Ok(updated)
}

/// Non-transactional metadata update for callers that own a transaction.
pub(crate) fn update_with_conn(
    conn: &Connection,
    image_id: &str,
    input: &ImageMetadataInput,
) -> Result<ImageMetadata> {
    let dominant_color = clean_dominant_color(input.dominant_color.as_deref())?;
    let visual_theme = clean_text(input.visual_theme.as_deref());
    let design_scheme = clean_text(input.design_scheme.as_deref());
    let exif_json = clean_text(input.exif_json.as_deref());

    let changed = conn.execute(
        "UPDATE image_metadata
         SET tone = ?2, dominant_color = ?3, visual_theme = ?4,
             design_scheme = ?5, exif_json = ?6,
             metadata_updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE image_id = ?1",
        params![
            image_id,
            input.tone.as_str(),
            dominant_color,
            visual_theme,
            design_scheme,
            exif_json
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "image metadata for {image_id}"
        )));
    }
    conn.execute(
        "UPDATE images
         SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?1",
        params![image_id],
    )?;
    get(conn, image_id)
}

/// Update only the user-defined classification fields.
pub fn set_user_fields(
    conn: &Connection,
    image_id: &str,
    visual_theme: Option<&str>,
    design_scheme: Option<&str>,
) -> Result<ImageMetadata> {
    let tx = conn.unchecked_transaction()?;
    let updated = set_user_fields_with_conn(&tx, image_id, visual_theme, design_scheme)?;
    tx.commit()?;
    Ok(updated)
}

fn set_user_fields_with_conn(
    conn: &Connection,
    image_id: &str,
    visual_theme: Option<&str>,
    design_scheme: Option<&str>,
) -> Result<ImageMetadata> {
    let visual_theme = clean_text(visual_theme);
    let design_scheme = clean_text(design_scheme);
    let changed = conn.execute(
        "UPDATE image_metadata
         SET visual_theme = ?2, design_scheme = ?3,
             metadata_updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE image_id = ?1",
        params![image_id, visual_theme, design_scheme],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "image metadata for {image_id}"
        )));
    }
    conn.execute(
        "UPDATE images
         SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?1",
        params![image_id],
    )?;
    get(conn, image_id)
}

pub fn delete(conn: &Connection, image_id: &str) -> Result<()> {
    let changed = conn.execute(
        "DELETE FROM image_metadata WHERE image_id = ?1",
        params![image_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "image metadata for {image_id}"
        )));
    }
    Ok(())
}
