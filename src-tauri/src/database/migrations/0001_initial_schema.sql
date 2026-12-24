-- OmaMuse initial schema (DATA_MODEL.md)
-- Statements are executed in a transaction by the migration runner.

CREATE TABLE collections (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    description TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE folders (
    id TEXT PRIMARY KEY NOT NULL,
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE RESTRICT,
    parent_id TEXT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (id, collection_id),
    FOREIGN KEY (parent_id, collection_id)
        REFERENCES folders(id, collection_id) ON DELETE RESTRICT
);

CREATE TABLE images (
    id TEXT PRIMARY KEY NOT NULL,
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE RESTRICT,
    folder_id TEXT,
    filename TEXT NOT NULL CHECK (length(filename) > 0),
    title TEXT,
    description TEXT,
    storage_key TEXT NOT NULL UNIQUE CHECK (length(storage_key) > 0),
    content_hash TEXT NOT NULL CHECK (length(content_hash) > 0),
    mime_type TEXT NOT NULL CHECK (length(mime_type) > 0),
    format TEXT NOT NULL CHECK (length(format) > 0),
    file_size INTEGER NOT NULL CHECK (file_size >= 0),
    width INTEGER NOT NULL CHECK (width > 0),
    height INTEGER NOT NULL CHECK (height > 0),
    aspect_ratio REAL GENERATED ALWAYS AS (CAST(width AS REAL) / CAST(height AS REAL)) STORED,
    is_favorite INTEGER NOT NULL DEFAULT 0 CHECK (is_favorite IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (folder_id, collection_id)
        REFERENCES folders(id, collection_id) ON DELETE RESTRICT
);

CREATE TABLE tags (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    name_normalized TEXT NOT NULL UNIQUE CHECK (length(name_normalized) > 0),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE image_tags (
    image_id TEXT NOT NULL REFERENCES images(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (image_id, tag_id)
);

CREATE TABLE image_metadata (
    image_id TEXT PRIMARY KEY NOT NULL REFERENCES images(id) ON DELETE CASCADE,
    tone TEXT NOT NULL DEFAULT 'unknown'
        CHECK (tone IN ('dark', 'light', 'mixed', 'unknown')),
    dominant_color TEXT CHECK (
        dominant_color IS NULL OR (
            length(dominant_color) = 7
            AND dominant_color GLOB '#[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]'
        )
    ),
    visual_theme TEXT,
    design_scheme TEXT,
    exif_json TEXT,
    metadata_updated_at TEXT NOT NULL
);

CREATE TABLE color_palettes (
    image_id TEXT NOT NULL REFERENCES images(id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK (position >= 0 AND position < 16),
    hex_color TEXT NOT NULL CHECK (
        length(hex_color) = 7
        AND hex_color GLOB '#[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]'
    ),
    PRIMARY KEY (image_id, position)
);

CREATE TABLE app_settings (
    key TEXT PRIMARY KEY NOT NULL CHECK (length(key) > 0),
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_images_collection_id ON images(collection_id);
CREATE INDEX idx_images_folder_id ON images(folder_id);
CREATE INDEX idx_images_is_favorite ON images(is_favorite);
CREATE INDEX idx_images_filename ON images(filename);
CREATE INDEX idx_images_created_at ON images(created_at);
CREATE INDEX idx_images_format ON images(format);
CREATE INDEX idx_images_content_hash ON images(content_hash);

CREATE INDEX idx_folders_collection_id ON folders(collection_id);
CREATE INDEX idx_folders_parent_id ON folders(parent_id);

CREATE INDEX idx_image_tags_tag_id ON image_tags(tag_id);

CREATE INDEX idx_image_metadata_tone ON image_metadata(tone);
CREATE INDEX idx_image_metadata_dominant_color ON image_metadata(dominant_color);
CREATE INDEX idx_image_metadata_visual_theme ON image_metadata(visual_theme);
CREATE INDEX idx_image_metadata_design_scheme ON image_metadata(design_scheme);
