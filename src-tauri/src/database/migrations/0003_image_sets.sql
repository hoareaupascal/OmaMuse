-- Multi-image sets: a set groups two or more existing image rows so they are
-- presented as one gallery card while each image keeps its own technical
-- metadata, palette, EXIF and managed files. Single images remain ordinary
-- `images` rows with no membership row.

CREATE TABLE image_sets (
    id TEXT PRIMARY KEY NOT NULL,
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE RESTRICT,
    folder_id TEXT,
    title TEXT,
    description TEXT,
    visual_theme TEXT,
    design_scheme TEXT,
    is_favorite INTEGER NOT NULL DEFAULT 0 CHECK (is_favorite IN (0, 1)),
    cover_image_id TEXT NOT NULL REFERENCES images(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (folder_id, collection_id)
        REFERENCES folders(id, collection_id) ON DELETE RESTRICT
);

CREATE TABLE image_set_members (
    set_id TEXT NOT NULL REFERENCES image_sets(id) ON DELETE CASCADE,
    image_id TEXT NOT NULL UNIQUE REFERENCES images(id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK (position >= 0),
    added_at TEXT NOT NULL,
    PRIMARY KEY (set_id, image_id),
    UNIQUE (set_id, position)
);

CREATE TABLE image_set_tags (
    set_id TEXT NOT NULL REFERENCES image_sets(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (set_id, tag_id)
);

CREATE INDEX idx_image_sets_collection_id ON image_sets(collection_id);
CREATE INDEX idx_image_sets_folder_id ON image_sets(folder_id);
CREATE INDEX idx_image_sets_is_favorite ON image_sets(is_favorite);
CREATE INDEX idx_image_sets_updated_at ON image_sets(updated_at);
CREATE INDEX idx_image_sets_created_at ON image_sets(created_at);
CREATE INDEX idx_image_set_tags_tag_id ON image_set_tags(tag_id);
