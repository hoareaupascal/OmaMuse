use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use uuid::Uuid;

use crate::database::repositories::{collections, folders};
use crate::database::validation::{normalize_hex_color, require_non_empty};
use crate::error::{AppError, Result};
use crate::models::{
    FilterFacets, GalleryImage, GalleryPage, GalleryQuery, GalleryScope, GallerySort, Image,
    NewImage, Tone,
};

const COLUMNS: &str = "id, collection_id, folder_id, filename, title, description, storage_key, \
content_hash, mime_type, format, file_size, width, height, aspect_ratio, is_favorite, \
created_at, updated_at";

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Image> {
    Ok(Image {
        id: row.get(0)?,
        collection_id: row.get(1)?,
        folder_id: row.get(2)?,
        filename: row.get(3)?,
        title: row.get(4)?,
        description: row.get(5)?,
        storage_key: row.get(6)?,
        content_hash: row.get(7)?,
        mime_type: row.get(8)?,
        format: row.get(9)?,
        file_size: row.get(10)?,
        width: row.get(11)?,
        height: row.get(12)?,
        aspect_ratio: row.get(13)?,
        is_favorite: row.get::<_, i64>(14)? != 0,
        created_at: row.get(15)?,
        updated_at: row.get(16)?,
    })
}

fn clean_text(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

pub fn create(conn: &Connection, input: &NewImage) -> Result<Image> {
    let id = Uuid::new_v4().to_string();
    create_with_id(conn, &id, input)
}

/// Create an image with a caller-provided UUID. The import pipeline generates
/// the ID before writing managed files so storage keys and database rows share
/// the same stable identifier.
pub fn create_with_id(conn: &Connection, id: &str, input: &NewImage) -> Result<Image> {
    Uuid::parse_str(id)
        .map_err(|_| AppError::InvalidInput(format!("invalid image id: {id}")))?;
    let filename = require_non_empty(&input.filename, "image filename")?;
    let storage_key = require_non_empty(&input.storage_key, "storage key")?;
    let content_hash = require_non_empty(&input.content_hash, "content hash")?;
    let mime_type = require_non_empty(&input.mime_type, "mime type")?;
    let format = require_non_empty(&input.format, "image format")?;
    if input.width <= 0 || input.height <= 0 {
        return Err(AppError::InvalidInput(
            "image width and height must be positive".to_string(),
        ));
    }
    if input.file_size < 0 {
        return Err(AppError::InvalidInput(
            "image file size must not be negative".to_string(),
        ));
    }
    let title = clean_text(input.title.as_deref());
    let description = clean_text(input.description.as_deref());

    conn.execute(
        "INSERT INTO images (
             id, collection_id, folder_id, filename, title, description,
             storage_key, content_hash, mime_type, format, file_size, width, height,
             is_favorite, created_at, updated_at
         )
         VALUES (
             ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13,
             0,
             strftime('%Y-%m-%dT%H:%M:%fZ','now'),
             strftime('%Y-%m-%dT%H:%M:%fZ','now')
         )",
        params![
            id,
            input.collection_id,
            input.folder_id,
            filename,
            title,
            description,
            storage_key,
            content_hash,
            mime_type,
            format,
            input.file_size,
            input.width,
            input.height,
        ],
    )?;
    get(conn, id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Image> {
    let sql = format!("SELECT {COLUMNS} FROM images WHERE id = ?1");
    conn.query_row(&sql, params![id], map_row)
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("image {id}")))
}

pub fn list_by_collection(conn: &Connection, collection_id: &str) -> Result<Vec<Image>> {
    let sql = format!(
        "SELECT {COLUMNS} FROM images
         WHERE collection_id = ?1
         ORDER BY created_at DESC, id ASC"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![collection_id], map_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

pub fn list_all(conn: &Connection) -> Result<Vec<Image>> {
    let sql = format!("SELECT {COLUMNS} FROM images ORDER BY created_at DESC, id ASC");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

pub fn find_by_content_hash(conn: &Connection, content_hash: &str) -> Result<Option<Image>> {
    let sql = format!(
        "SELECT {COLUMNS} FROM images WHERE content_hash = ?1 ORDER BY created_at ASC, id ASC LIMIT 1"
    );
    conn.query_row(&sql, params![content_hash], map_row)
        .optional()
        .map_err(AppError::from)
}

pub fn update_details(
    conn: &Connection,
    id: &str,
    title: Option<&str>,
    description: Option<&str>,
) -> Result<Image> {
    let title = clean_text(title);
    let description = clean_text(description);
    let changed = conn.execute(
        "UPDATE images
         SET title = ?1, description = ?2,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?3",
        params![title, description, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("image {id}")));
    }
    get(conn, id)
}

pub fn set_favorite(conn: &Connection, id: &str, favorite: bool) -> Result<Image> {
    let changed = conn.execute(
        "UPDATE images
         SET is_favorite = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?2",
        params![if favorite { 1 } else { 0 }, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("image {id}")));
    }
    get(conn, id)
}

pub fn set_folder(conn: &Connection, id: &str, folder_id: Option<&str>) -> Result<Image> {
    let image = get(conn, id)?;
    if let Some(folder_id) = folder_id {
        let folder = folders::get(conn, folder_id)?;
        if folder.collection_id != image.collection_id {
            return Err(AppError::InvalidInput(
                "folder belongs to a different collection than the image".to_string(),
            ));
        }
    }
    conn.execute(
        "UPDATE images
         SET folder_id = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?2",
        params![folder_id, id],
    )?;
    get(conn, id)
}

/// Delete an image row and return it (with its storage key) so a higher layer
/// can remove the managed files. Metadata, palette and tag links cascade in
/// SQLite; this function never touches the filesystem.
pub fn delete(conn: &Connection, id: &str) -> Result<Image> {
    let image = get(conn, id)?;
    conn.execute("DELETE FROM images WHERE id = ?1", params![id])?;
    Ok(image)
}

/// Move an image to another collection/folder. The destination folder (when
/// present) must belong to the destination collection.
pub fn move_image(
    conn: &Connection,
    id: &str,
    collection_id: &str,
    folder_id: Option<&str>,
) -> Result<Image> {
    let _image = get(conn, id)?;
    collections::get(conn, collection_id)?;
    if let Some(folder_id) = folder_id {
        let folder = folders::get(conn, folder_id)?;
        if folder.collection_id != collection_id {
            return Err(AppError::InvalidInput(
                "folder belongs to a different collection than the destination".to_string(),
            ));
        }
    }
    conn.execute(
        "UPDATE images
         SET collection_id = ?1, folder_id = ?2,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = ?3",
        params![collection_id, folder_id, id],
    )?;
    get(conn, id)
}

type RawGalleryRow = (
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    i64,
    i64,
    f64,
    i64,
    String,
    Option<String>,
    String,
    String,
);

fn map_gallery_raw(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawGalleryRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
        row.get(8)?,
        row.get(9)?,
        row.get(10)?,
        row.get(11)?,
        row.get(12)?,
    ))
}

fn gallery_from_raw(raw: RawGalleryRow) -> GalleryImage {
    let tone = raw.9.parse::<Tone>().unwrap_or(Tone::Unknown);
    GalleryImage {
        id: raw.0,
        collection_id: raw.1,
        folder_id: raw.2,
        filename: raw.3,
        title: raw.4,
        width: raw.5,
        height: raw.6,
        aspect_ratio: raw.7,
        is_favorite: raw.8 != 0,
        tone,
        dominant_color: raw.10,
        created_at: raw.11,
        updated_at: raw.12,
    }
}

const GALLERY_SELECT: &str = "SELECT i.id, i.collection_id, i.folder_id, i.filename, i.title, i.width, i.height, i.aspect_ratio, i.is_favorite, COALESCE(m.tone, 'unknown'), m.dominant_color, i.created_at, i.updated_at FROM images i LEFT JOIN image_metadata m ON m.image_id = i.id";

pub fn get_gallery(conn: &Connection, id: &str) -> Result<GalleryImage> {
    let sql = format!("{GALLERY_SELECT} WHERE i.id = ?1");
    let raw: Option<RawGalleryRow> = conn
        .query_row(&sql, params![id], map_gallery_raw)
        .optional()?;
    raw.map(gallery_from_raw)
        .ok_or_else(|| AppError::NotFound(format!("image {id}")))
}

fn escape_like(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for character in input.chars() {
        if matches!(character, '%' | '_' | '\\') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

fn clean_filter_value(value: Option<&String>) -> Option<&str> {
    value.map(|text| text.trim()).filter(|text| !text.is_empty())
}

/// Paged gallery query for the main library views with search, filters and
/// sorting. All filter values are bound parameters; sort order is chosen from
/// a fixed whitelist of columns.
///
/// - Scope: `all`, `favorites`, `collection` (folders included), `folder`
///   (folder subtree).
/// - Search terms are whitespace-separated and all must match at least one of
///   title, filename, description or tag name (case-insensitive substring).
/// - Filters combine with AND: format, tone, dominant color, visual theme,
///   design scheme, minimum long edge, tag.
pub fn list_gallery(conn: &Connection, query: &GalleryQuery) -> Result<GalleryPage> {
    let limit = query.limit.clamp(1, 200);
    let offset = query.offset.max(0);

    let mut cte = "";
    let mut conditions: Vec<String> = Vec::new();
    let mut filter_params: Vec<Value> = Vec::new();

    match query.scope {
        GalleryScope::All => {}
        GalleryScope::Favorites => conditions.push("i.is_favorite = 1".to_string()),
        GalleryScope::Collection => {
            let collection_id = query.collection_id.clone().ok_or_else(|| {
                AppError::InvalidInput("collection scope requires collectionId".to_string())
            })?;
            conditions.push("i.collection_id = ?".to_string());
            filter_params.push(Value::Text(collection_id));
        }
        GalleryScope::Folder => {
            let folder_id = query.folder_id.clone().ok_or_else(|| {
                AppError::InvalidInput("folder scope requires folderId".to_string())
            })?;
            cte = "WITH RECURSIVE subtree(id) AS (
                       SELECT ?
                       UNION ALL
                       SELECT f.id FROM folders f JOIN subtree s ON f.parent_id = s.id
                   ) ";
            conditions.push("i.folder_id IN (SELECT id FROM subtree)".to_string());
            filter_params.push(Value::Text(folder_id));
        }
    }

    let filters = &query.filters;

    if let Some(search) = clean_filter_value(filters.search.as_ref()) {
        for term in search.split_whitespace() {
            let pattern = format!("%{}%", escape_like(term));
            let tag_pattern = format!("%{}%", escape_like(&term.to_lowercase()));
            conditions.push(
                "(COALESCE(i.title, '') LIKE ? ESCAPE '\\' \
                  OR i.filename LIKE ? ESCAPE '\\' \
                  OR COALESCE(i.description, '') LIKE ? ESCAPE '\\' \
                  OR EXISTS (SELECT 1 FROM image_tags it \
                             JOIN tags t ON t.id = it.tag_id \
                             WHERE it.image_id = i.id \
                               AND t.name_normalized LIKE ? ESCAPE '\\'))"
                    .to_string(),
            );
            filter_params.push(Value::Text(pattern.clone()));
            filter_params.push(Value::Text(pattern.clone()));
            filter_params.push(Value::Text(pattern));
            filter_params.push(Value::Text(tag_pattern));
        }
    }

    if let Some(format) = clean_filter_value(filters.format.as_ref()) {
        conditions.push("UPPER(i.format) = UPPER(?)".to_string());
        filter_params.push(Value::Text(format.to_string()));
    }
    if let Some(tone) = clean_filter_value(filters.tone.as_ref()) {
        conditions.push("COALESCE(m.tone, 'unknown') = ?".to_string());
        filter_params.push(Value::Text(tone.to_ascii_lowercase()));
    }
    if let Some(color) = clean_filter_value(filters.dominant_color.as_ref()) {
        let normalized = normalize_hex_color(color)?;
        conditions.push("m.dominant_color = ?".to_string());
        filter_params.push(Value::Text(normalized));
    }
    if let Some(theme) = clean_filter_value(filters.visual_theme.as_ref()) {
        conditions.push("m.visual_theme = ? COLLATE NOCASE".to_string());
        filter_params.push(Value::Text(theme.to_string()));
    }
    if let Some(scheme) = clean_filter_value(filters.design_scheme.as_ref()) {
        conditions.push("m.design_scheme = ? COLLATE NOCASE".to_string());
        filter_params.push(Value::Text(scheme.to_string()));
    }
    if let Some(min_long_edge) = filters.min_long_edge {
        if min_long_edge > 0 {
            conditions.push("MAX(i.width, i.height) >= ?".to_string());
            filter_params.push(Value::Integer(min_long_edge));
        }
    }
    if let Some(tag_id) = clean_filter_value(filters.tag_id.as_ref()) {
        conditions.push(
            "EXISTS (SELECT 1 FROM image_tags fit WHERE fit.image_id = i.id AND fit.tag_id = ?)"
                .to_string(),
        );
        filter_params.push(Value::Text(tag_id.to_string()));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let join = "LEFT JOIN image_metadata m ON m.image_id = i.id";
    let count_sql = format!("{cte}SELECT COUNT(*) FROM images i {join} {where_clause}");
    let total: i64 = conn.query_row(
        &count_sql,
        params_from_iter(filter_params.iter()),
        |row| row.get(0),
    )?;

    let order_by = match query.sort {
        GallerySort::Recent => "i.created_at DESC, i.id ASC",
        GallerySort::Modified => "i.updated_at DESC, i.id ASC",
        GallerySort::Filename => "i.filename COLLATE NOCASE ASC, i.id ASC",
        GallerySort::Dimensions => "(i.width * i.height) DESC, i.id ASC",
        GallerySort::Size => "i.file_size DESC, i.id ASC",
    };
    let items_sql = format!(
        "{cte}{GALLERY_SELECT} {where_clause} ORDER BY {order_by} LIMIT ? OFFSET ?"
    );
    let mut item_params = filter_params;
    item_params.push(Value::Integer(limit));
    item_params.push(Value::Integer(offset));

    let mut statement = conn.prepare(&items_sql)?;
    let rows = statement.query_map(params_from_iter(item_params.iter()), map_gallery_raw)?;
    let raw_rows: Vec<RawGalleryRow> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let items = raw_rows.into_iter().map(gallery_from_raw).collect();

    Ok(GalleryPage {
        items,
        total,
        offset,
        limit,
    })
}

fn distinct_strings(conn: &Connection, sql: &str) -> Result<Vec<String>> {
    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(AppError::from)
}

/// Distinct values available for filter menus.
pub fn filter_facets(conn: &Connection) -> Result<FilterFacets> {
    Ok(FilterFacets {
        formats: distinct_strings(
            conn,
            "SELECT DISTINCT format FROM images ORDER BY format COLLATE NOCASE ASC",
        )?,
        tones: distinct_strings(
            conn,
            "SELECT DISTINCT tone FROM image_metadata ORDER BY tone ASC",
        )?,
        dominant_colors: distinct_strings(
            conn,
            "SELECT DISTINCT dominant_color FROM image_metadata
             WHERE dominant_color IS NOT NULL
             ORDER BY dominant_color ASC",
        )?,
        visual_themes: distinct_strings(
            conn,
            "SELECT DISTINCT visual_theme FROM image_metadata
             WHERE visual_theme IS NOT NULL AND trim(visual_theme) <> ''
             ORDER BY visual_theme COLLATE NOCASE ASC",
        )?,
        design_schemes: distinct_strings(
            conn,
            "SELECT DISTINCT design_scheme FROM image_metadata
             WHERE design_scheme IS NOT NULL AND trim(design_scheme) <> ''
             ORDER BY design_scheme COLLATE NOCASE ASC",
        )?,
    })
}
