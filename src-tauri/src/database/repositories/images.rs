use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use uuid::Uuid;

use crate::database::repositories::{collections, folders};
use crate::database::validation::{normalize_hex_color, require_non_empty};
use crate::error::{AppError, Result};
use crate::models::{
    FilterFacets, GalleryCardKind, GalleryImage, GalleryPage, GalleryQuery, GalleryScope,
    GallerySort, Image, NewImage, Tone,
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
    String,
    i64,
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
        row.get(13)?,
        row.get(14)?,
        row.get(15)?,
    ))
}

fn gallery_from_raw(raw: RawGalleryRow) -> GalleryImage {
    let kind = match raw.0.as_str() {
        "set" => GalleryCardKind::Set,
        _ => GalleryCardKind::Image,
    };
    let tone = raw.12.parse::<Tone>().unwrap_or(Tone::Unknown);
    GalleryImage {
        kind,
        id: raw.1,
        cover_image_id: raw.2,
        image_count: raw.3,
        collection_id: raw.4,
        folder_id: raw.5,
        filename: raw.6,
        title: raw.7,
        width: raw.8,
        height: raw.9,
        aspect_ratio: raw.10,
        is_favorite: raw.11 != 0,
        tone,
        dominant_color: raw.13,
        created_at: raw.14,
        updated_at: raw.15,
    }
}

/// Cards are either standalone images (no set membership) or image sets
/// presented by their cover. Sets count as one card and are sorted/faceted
/// using their cover image's technical metadata.
const CARDS_CTE: &str = "cards AS (
    SELECT 'image' AS kind, i.id AS id, i.id AS cover_image_id, 1 AS image_count,
           i.collection_id, i.folder_id, i.filename, i.title, i.description,
           i.width, i.height, i.aspect_ratio, i.is_favorite,
           COALESCE(m.tone, 'unknown') AS tone, m.dominant_color,
           m.visual_theme AS visual_theme, m.design_scheme AS design_scheme,
           i.format, i.file_size, i.created_at, i.updated_at
    FROM images i
    LEFT JOIN image_metadata m ON m.image_id = i.id
    WHERE NOT EXISTS (SELECT 1 FROM image_set_members sm WHERE sm.image_id = i.id)
    UNION ALL
    SELECT 'set' AS kind, s.id AS id, s.cover_image_id AS cover_image_id,
           (SELECT COUNT(*) FROM image_set_members sm2 WHERE sm2.set_id = s.id) AS image_count,
           s.collection_id, s.folder_id,
           ci.filename AS filename, s.title AS title, s.description AS description,
           ci.width AS width, ci.height AS height, ci.aspect_ratio AS aspect_ratio,
           s.is_favorite AS is_favorite,
           COALESCE(cm.tone, 'unknown') AS tone, cm.dominant_color,
           s.visual_theme AS visual_theme, s.design_scheme AS design_scheme,
           ci.format AS format, ci.file_size AS file_size,
           s.created_at AS created_at, s.updated_at AS updated_at
    FROM image_sets s
    JOIN images ci ON ci.id = s.cover_image_id
    LEFT JOIN image_metadata cm ON cm.image_id = s.cover_image_id
)";

const CARD_FIELDS: &str = "c.kind, c.id, c.cover_image_id, c.image_count, c.collection_id, \
c.folder_id, c.filename, c.title, c.width, c.height, c.aspect_ratio, c.is_favorite, c.tone, \
c.dominant_color, c.created_at, c.updated_at";

pub fn get_gallery(conn: &Connection, id: &str) -> Result<GalleryImage> {
    let sql = format!("WITH {CARDS_CTE} SELECT {CARD_FIELDS} FROM cards c WHERE c.id = ?1");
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

    let mut folder_cte = "";
    let mut conditions: Vec<String> = Vec::new();
    let mut filter_params: Vec<Value> = Vec::new();

    match query.scope {
        GalleryScope::All => {}
        GalleryScope::Favorites => conditions.push("c.is_favorite = 1".to_string()),
        GalleryScope::Collection => {
            let collection_id = query.collection_id.clone().ok_or_else(|| {
                AppError::InvalidInput("collection scope requires collectionId".to_string())
            })?;
            conditions.push("c.collection_id = ?".to_string());
            filter_params.push(Value::Text(collection_id));
        }
        GalleryScope::Folder => {
            let folder_id = query.folder_id.clone().ok_or_else(|| {
                AppError::InvalidInput("folder scope requires folderId".to_string())
            })?;
            folder_cte = "subtree(id) AS (
                       SELECT ?
                       UNION ALL
                       SELECT f.id FROM folders f JOIN subtree s ON f.parent_id = s.id
                   ), ";
            conditions.push("c.folder_id IN (SELECT id FROM subtree)".to_string());
            filter_params.push(Value::Text(folder_id));
        }
    }
    let with_clause = if folder_cte.is_empty() {
        format!("WITH {CARDS_CTE} ")
    } else {
        format!("WITH RECURSIVE {folder_cte}{CARDS_CTE} ")
    };

    let filters = &query.filters;

    if let Some(search) = clean_filter_value(filters.search.as_ref()) {
        for term in search.split_whitespace() {
            let pattern = format!("%{}%", escape_like(term));
            let tag_pattern = format!("%{}%", escape_like(&term.to_lowercase()));
            conditions.push(
                "(COALESCE(c.title, '') LIKE ? ESCAPE '\\' \
                  OR c.filename LIKE ? ESCAPE '\\' \
                  OR COALESCE(c.description, '') LIKE ? ESCAPE '\\' \
                  OR EXISTS (SELECT 1 FROM image_tags it \
                             JOIN tags t ON t.id = it.tag_id \
                             WHERE c.kind = 'image' AND it.image_id = c.id \
                               AND t.name_normalized LIKE ? ESCAPE '\\') \
                  OR EXISTS (SELECT 1 FROM image_set_tags st \
                             JOIN tags t ON t.id = st.tag_id \
                             WHERE c.kind = 'set' AND st.set_id = c.id \
                               AND t.name_normalized LIKE ? ESCAPE '\\') \
                  OR EXISTS (SELECT 1 FROM image_set_members sm \
                             JOIN images mi ON mi.id = sm.image_id \
                             WHERE c.kind = 'set' AND sm.set_id = c.id \
                               AND mi.filename LIKE ? ESCAPE '\\'))"
                    .to_string(),
            );
            filter_params.push(Value::Text(pattern.clone()));
            filter_params.push(Value::Text(pattern.clone()));
            filter_params.push(Value::Text(pattern.clone()));
            filter_params.push(Value::Text(tag_pattern.clone()));
            filter_params.push(Value::Text(tag_pattern));
            filter_params.push(Value::Text(pattern));
        }
    }

    // Image-technical filters (format, tone, dominant color, resolution) match
    // a standalone image itself or, for a set, any member image. They are
    // combined so a single member must satisfy all active technical filters.
    let mut card_image_conditions: Vec<String> = Vec::new();
    let mut member_image_conditions: Vec<String> = Vec::new();
    let mut card_image_params: Vec<Value> = Vec::new();
    let mut member_image_params: Vec<Value> = Vec::new();

    if let Some(format) = clean_filter_value(filters.format.as_ref()) {
        card_image_conditions.push("UPPER(c.format) = UPPER(?)".to_string());
        member_image_conditions.push("UPPER(fi.format) = UPPER(?)".to_string());
        card_image_params.push(Value::Text(format.to_string()));
        member_image_params.push(Value::Text(format.to_string()));
    }
    if let Some(tone) = clean_filter_value(filters.tone.as_ref()) {
        card_image_conditions.push("c.tone = ?".to_string());
        member_image_conditions.push("COALESCE(fm.tone, 'unknown') = ?".to_string());
        card_image_params.push(Value::Text(tone.to_ascii_lowercase()));
        member_image_params.push(Value::Text(tone.to_ascii_lowercase()));
    }
    if let Some(color) = clean_filter_value(filters.dominant_color.as_ref()) {
        let normalized = normalize_hex_color(color)?;
        card_image_conditions.push("c.dominant_color = ?".to_string());
        member_image_conditions.push("fm.dominant_color = ?".to_string());
        card_image_params.push(Value::Text(normalized.clone()));
        member_image_params.push(Value::Text(normalized));
    }
    if let Some(min_long_edge) = filters.min_long_edge {
        if min_long_edge > 0 {
            card_image_conditions.push("MAX(c.width, c.height) >= ?".to_string());
            member_image_conditions.push("MAX(fi.width, fi.height) >= ?".to_string());
            card_image_params.push(Value::Integer(min_long_edge));
            member_image_params.push(Value::Integer(min_long_edge));
        }
    }
    if !card_image_conditions.is_empty() {
        conditions.push(format!(
            "((c.kind = 'image' AND {}) OR (c.kind = 'set' AND EXISTS (\
                 SELECT 1 FROM image_set_members sm \
                 JOIN images fi ON fi.id = sm.image_id \
                 LEFT JOIN image_metadata fm ON fm.image_id = fi.id \
                 WHERE sm.set_id = c.id AND {})))",
            card_image_conditions.join(" AND "),
            member_image_conditions.join(" AND ")
        ));
        filter_params.extend(card_image_params);
        filter_params.extend(member_image_params);
    }

    if let Some(theme) = clean_filter_value(filters.visual_theme.as_ref()) {
        conditions.push("c.visual_theme = ? COLLATE NOCASE".to_string());
        filter_params.push(Value::Text(theme.to_string()));
    }
    if let Some(scheme) = clean_filter_value(filters.design_scheme.as_ref()) {
        conditions.push("c.design_scheme = ? COLLATE NOCASE".to_string());
        filter_params.push(Value::Text(scheme.to_string()));
    }
    if let Some(tag_id) = clean_filter_value(filters.tag_id.as_ref()) {
        conditions.push(
            "((c.kind = 'image' AND EXISTS (SELECT 1 FROM image_tags fit \
                 WHERE fit.image_id = c.id AND fit.tag_id = ?)) \
              OR (c.kind = 'set' AND EXISTS (SELECT 1 FROM image_set_tags fst \
                 WHERE fst.set_id = c.id AND fst.tag_id = ?)))"
                .to_string(),
        );
        filter_params.push(Value::Text(tag_id.to_string()));
        filter_params.push(Value::Text(tag_id.to_string()));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!("{with_clause}SELECT COUNT(*) FROM cards c {where_clause}");
    let total: i64 = conn.query_row(
        &count_sql,
        params_from_iter(filter_params.iter()),
        |row| row.get(0),
    )?;

    let order_by = match query.sort {
        GallerySort::Recent => "c.created_at DESC, c.id ASC",
        GallerySort::Modified => "c.updated_at DESC, c.id ASC",
        GallerySort::Filename => "c.filename COLLATE NOCASE ASC, c.id ASC",
        GallerySort::Dimensions => "(c.width * c.height) DESC, c.id ASC",
        GallerySort::Size => "c.file_size DESC, c.id ASC",
    };
    let items_sql = format!(
        "{with_clause}SELECT {CARD_FIELDS} FROM cards c {where_clause} ORDER BY {order_by} LIMIT ? OFFSET ?"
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
            "SELECT visual_theme FROM (
                 SELECT visual_theme FROM image_metadata
                 WHERE visual_theme IS NOT NULL AND trim(visual_theme) <> ''
                 UNION
                 SELECT visual_theme FROM image_sets
                 WHERE visual_theme IS NOT NULL AND trim(visual_theme) <> ''
             ) ORDER BY visual_theme COLLATE NOCASE ASC",
        )?,
        design_schemes: distinct_strings(
            conn,
            "SELECT design_scheme FROM (
                 SELECT design_scheme FROM image_metadata
                 WHERE design_scheme IS NOT NULL AND trim(design_scheme) <> ''
                 UNION
                 SELECT design_scheme FROM image_sets
                 WHERE design_scheme IS NOT NULL AND trim(design_scheme) <> ''
             ) ORDER BY design_scheme COLLATE NOCASE ASC",
        )?,
    })
}
