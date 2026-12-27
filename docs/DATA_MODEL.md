# OmaMuse — Data Model

## 1. Overview

OmaMuse uses SQLite as its primary local database.

The database stores all structured information required to manage the visual inspiration library.

Original image files are stored in the local filesystem, not inside SQLite.

The data model must support:

- Images.
- Multi-image sets (ordered groups of images presented as one gallery card).
- Collections.
- Nested folders.
- Tags.
- Image-tag and set-tag relationships.
- Favorites (per image or shared per set).
- Image metadata.
- Color palettes.
- Application settings.

### Core Principles

- Local-first data ownership.
- Stable internal identifiers.
- Clear entity relationships.
- Normalized relational structure.
- Versioned database migrations.
- Efficient search and filtering.
- Future synchronization compatibility.

Avoid unnecessary database complexity.

---

## 2. Entity Relationship Overview

The main relationships are:

```text
Collection
    |
    └── Folder (optional hierarchy)
            |
            └── Images

Image
    |
    ├── Image Tags ─── Tags
    |
    ├── Image Metadata
    |
    └── Color Palette

Image Set
    |
    ├── Set Members ─── Images (ordered, one set per image)
    |
    └── Set Tags ─── Tags

Application Settings
```

### Relationship Rules

- A collection can contain multiple folders.
- Folders can contain nested folders.
- A folder can contain multiple images and image sets.
- An image belongs to one primary collection.
- An image can optionally belong directly to a collection without a folder.
- An image can have multiple tags.
- A tag can be associated with multiple images and image sets.
- Each image has one associated metadata record.
- Each image has one associated extracted color palette.
- Favorites are represented as an image property for standalone images, or as a shared set property for images inside a set.
- An image may belong to at most one image set. Images not in a set remain ordinary single-image entries.
- A set owns its shared metadata (title, description, collection, folder, tags, favorite, visual theme, design scheme), its cover selection and the ordered membership of at least two images.

Collections and tags serve different purposes and must not be conflated.

---

## 3. Identifier Strategy

Use UUIDs as stable identifiers for primary entities.

Recommended representation: TEXT UUIDs.

Entities requiring stable IDs:

- Images.
- Image sets.
- Collections.
- Folders.
- Tags.

Stable identifiers are important for future synchronization and storage references.

Do not use filesystem paths or filenames as primary identifiers.

---

## 4. Images Table

The `images` table represents the core visual assets stored in OmaMuse.

### Proposed Schema

| Column | Type | Description |
|---|---|---|
| id | TEXT | Primary UUID |
| collection_id | TEXT | Required collection reference |
| folder_id | TEXT | Optional folder reference |
| filename | TEXT | Original filename |
| title | TEXT | User-defined title |
| description | TEXT | Optional description |
| storage_key | TEXT | Relative storage reference |
| content_hash | TEXT | Hash of original bytes for duplicate detection |
| mime_type | TEXT | Image MIME type |
| format | TEXT | File format |
| file_size | INTEGER | Size in bytes |
| width | INTEGER | Display width (EXIF orientation applied) |
| height | INTEGER | Display height (EXIF orientation applied) |
| aspect_ratio | REAL | Derived width / height |
| is_favorite | INTEGER | Boolean |
| created_at | TEXT | Import / record creation timestamp |
| updated_at | TEXT | Last modification timestamp |

### Rules

- `id` is the primary key (UUID stored as TEXT).
- `collection_id` is NOT NULL and references `collections(id)` with `ON DELETE RESTRICT`. An image always belongs to exactly one collection.
- `folder_id` may be NULL. When present, `(folder_id, collection_id)` must reference a folder in the same collection via a composite foreign key. Delete behavior is handled by the service transaction before folder deletion (see §6).
- `storage_key` must be a relative storage reference, unique per image (for example `images/<uuid>.<ext>`). Never store absolute paths.
- `content_hash` stores a lowercase hex digest of the original file bytes and is indexed. The current implementation uses BLAKE3 (64 lowercase hex characters); SHA-256 is an acceptable alternative. Duplicate detection uses this hash; imports that match an existing hash are skipped by default and reported with the existing image ID.
- `filename` preserves the original filename even when the internal storage filename differs.
- `width` and `height` are display dimensions after applying EXIF orientation; the original file bytes remain untouched.
- `aspect_ratio` is derived from `width / height`; implement it as a generated column or compute it in queries to avoid drift.
- `file_size` is stored in bytes.
- `is_favorite` is NOT NULL, defaults to 0, and is constrained to 0 or 1.
- `created_at` and `updated_at` use UTC ISO-8601 timestamps with millisecond precision (`YYYY-MM-DDTHH:MM:SS.SSSZ`). `created_at` is the import/record creation time; `updated_at` changes on metadata or favorite updates. There is no separate `imported_at` column.

The original filename must remain available even if the internal storage filename differs.

### Image Storage Example

```text
id:  UUID
filename: living-room-reference.jpg
storage_key: images/<image-id>.jpg
width: 1920
height: 1080
format: JPEG
is_favorite: 1
```

### Multi-Image Sets (schema v3)

Sets group existing image rows so they appear as one gallery card while every image keeps its own managed original, derivatives, dimensions, format, size, tone, dominant color, palette and EXIF. Shared metadata is stored once on the set, not duplicated across member images.

#### `image_sets` Table

| Column | Type | Description |
|---|---|---|
| id | TEXT | Primary UUID |
| collection_id | TEXT | Required collection reference |
| folder_id | TEXT | Optional folder reference |
| title | TEXT | Optional shared set title |
| description | TEXT | Optional shared description |
| visual_theme | TEXT | Optional shared visual theme |
| design_scheme | TEXT | Optional shared design scheme |
| is_favorite | INTEGER | Shared favorite flag (0/1) |
| cover_image_id | TEXT | Required member image used as the gallery cover |
| created_at | TEXT | Creation timestamp |
| updated_at | TEXT | Last modification timestamp |

#### `image_set_members` Table

| Column | Type | Description |
|---|---|---|
| set_id | TEXT | Set reference (`ON DELETE CASCADE`) |
| image_id | TEXT | Unique image reference (`ON DELETE CASCADE`) |
| position | INTEGER | Stable 0-based display/carousel order, unique per set |
| added_at | TEXT | Membership timestamp |

Composite primary key `(set_id, image_id)` plus `UNIQUE(image_id)` ensures an image belongs to at most one set.

#### `image_set_tags` Table

| Column | Type | Description |
|---|---|---|
| set_id | TEXT | Set reference (`ON DELETE CASCADE`) |
| tag_id | TEXT | Tag reference (`ON DELETE CASCADE`) |
| created_at | TEXT | Association timestamp |

Composite primary key `(set_id, tag_id)`.

#### Set Rules

- `cover_image_id` references `images(id)` with `ON DELETE RESTRICT`; services must choose a new cover or dissolve/delete the set before deleting that image.
- `collection_id`/`folder_id` use the same collection and composite same-collection folder constraints as images. Set moves update the set and its member image rows in one transaction so existing collection/folder counts and constraints stay consistent.
- Shared metadata lives on `image_sets` (and set tags in `image_set_tags`). Member image rows keep only image-specific fields; their `title`/`description`/tag links are cleared and `is_favorite` is false while grouped. `image_metadata` keeps per-image automatic metadata (tone, dominant color, EXIF) and palette rows remain per image.
- The first successfully imported image in a multi-file import is the default cover; membership order follows import selection order and is user-reorderable.
- Removing one image from a set with three or more members deletes only its membership row, compacts positions, picks a new cover if needed and leaves the removed image as a standalone single-image entry (files untouched).
- Removing an image from a two-image set dissolves the set: the remaining image inherits the set's shared metadata and tags, and both images remain in the library as single-image entries.
- Deleting an entire set removes the set, member image rows, metadata/palette/tag links and managed files using the same staged safe-deletion sequence as a single image. Tag rows themselves remain.
- Direct image-level delete/favorite/move/metadata edit operations are refused for set members with a clear conflict error to preserve set integrity.
- Folder deletion clears `image_sets.folder_id` alongside images; sets and their images are not deleted.
- Migration 3 adds these tables and indexes without modifying or copying existing single-image rows; pre-migration databases are backed up by the migration runner.

---

## 5. Collections Table

Collections represent the main organizational units of the library.

Examples:

- UI / UX Design
- Web Design
- Mobile Apps
- Interior Design
- Architecture
- Typography
- Wallpapers
- Photography
- Miscellaneous

### Proposed Schema

| Column | Type | Description |
|---|---|---|
| id | TEXT | Primary UUID |
| name | TEXT | Collection name |
| description | TEXT | Optional description |
| sort_order | INTEGER | Display order |
| created_at | TEXT | Creation timestamp |
| updated_at | TEXT | Modification timestamp |

### Rules

- Collection names must not be empty (trim whitespace before validation).
- Collection IDs remain stable when renamed.
- Collections are flat in V1: collections do not nest; folders provide hierarchy inside a collection.
- Collections can contain multiple folders and images.
- Imports without an explicit destination collection use an automatically created collection named `Unsorted` (reused if it already exists).
- Collection ordering should be user-configurable.

### Deletion Policy

- `images.collection_id` uses `ON DELETE RESTRICT`; the database refuses to silently remove a collection that still owns images.
- Deleting a non-empty collection is blocked unless the user explicitly chooses a destination collection to move its images and folders into, or empties it first. The service performs the move in a transaction before deleting the collection.
- Deleting a collection must never silently delete original images or their derivatives.

---

## 6. Folders Table

Folders provide hierarchical organization inside collections.

Example:

```text
Interior Design
    |
    ├── Living Room
    |      ├── Japandi
    |      └── Scandinavian
    |
    ├── Kitchen
    |
    └── Bedroom
```

### Proposed Schema

| Column | Type | Description |
|---|---|---|
| id | TEXT | Primary UUID |
| collection_id | TEXT | Parent collection |
| parent_id | TEXT | Optional parent folder |
| name | TEXT | Folder name |
| sort_order | INTEGER | Display order |
| created_at | TEXT | Creation timestamp |
| updated_at | TEXT | Modification timestamp |

### Rules

- A folder belongs to one collection (`collection_id` NOT NULL, FK `collections(id)` with `ON DELETE RESTRICT`).
- A folder can have one parent folder (`parent_id` nullable).
- Parent folders must belong to the same collection. Enforce this with a composite FK: add `UNIQUE(id, collection_id)` on `folders` and reference `(parent_id, collection_id) -> folders(id, collection_id)`.
- Images can be associated with a folder through `folder_id`. Enforce same-collection membership with a composite FK on images: `(folder_id, collection_id) -> folders(id, collection_id)`.
- Use `ON DELETE RESTRICT` (or NO ACTION) on these composite foreign keys. Do not use `ON DELETE SET NULL` on a composite key containing `collection_id`, because SQLite would null both columns and violate the image's required collection.
- Nested folders are supported within a single collection.
- Prevent circular folder relationships in the service layer with a recursive-CTE check inside the transaction before updating `parent_id`.
- Folder names must not be empty.
- Folder names should be unique within the same parent (or within the collection root) using case-insensitive comparison where practical.

### Folder Deletion Policy

- Folder deletion never deletes original image files.
- In one transaction, the service first moves images in the folder to the collection root (`folder_id = NULL`) or to an explicitly chosen destination folder, then handles child folders: either reparent them or delete only the explicitly selected empty/reparented subtree.
- The implemented Phase 2 repository behavior moves images in the deleted folder to the collection root and reparents its child folders to the deleted folder's parent. Nothing is silently deleted except the selected folder row.
- Because the composite image FK is `ON DELETE RESTRICT`, the service must clear/move references before deleting folder rows.
- Folder deletion must not silently delete images; child folder deletion requires explicit user intent.

Images can be associated with a folder through `folder_id`.

When `folder_id` is NULL, the image belongs directly to its collection.

---

## 7. Tags Table

Tags provide flexible classification independently of collections and folders.

Examples:

- Minimalist
- Japandi
- Dark UI
- Dashboard
- Typography
- Glassmorphism
- Brutalist
- Scandinavian
- Warm Lighting

### Proposed Schema

| Column | Type | Description |
|---|---|---|
| id | TEXT | Primary UUID |
| name | TEXT | Display tag name |
| name_normalized | TEXT | Normalized lookup key (trimmed, NFC, Unicode lowercase) |
| created_at | TEXT | Creation timestamp |
| updated_at | TEXT | Modification timestamp |

### Rules

- Tag names must not be empty after trimming whitespace.
- Tag names are unique case-insensitively. Because SQLite `COLLATE NOCASE` is ASCII-only, store a normalized lookup key (`name_normalized`, trimmed + Unicode NFC + lowercase) and put a UNIQUE index on it; preserve the user-facing `name` for display.
- Tags can be reused across multiple images and collections.
- Renaming a tag updates its displayed name/normalized key without changing its ID.
- Deleting a tag must not delete associated images; it only removes image-tag associations.

Tags should be independent of collections.

For example, the same `Minimalist` tag can be used in UI Design, Architecture and Interior Design.

---

## 8. Image Tags Junction Table

This table implements the many-to-many relationship between images and tags.

### Proposed Schema

| Column | Type | Description |
|---|---|---|
| image_id | TEXT | Image reference |
| tag_id | TEXT | Tag reference |
| created_at | TEXT | Association timestamp |

### Rules

- Composite primary key: `image_id + tag_id`.
- `image_id` references `images(id)` with `ON DELETE CASCADE`; `tag_id` references `tags(id)` with `ON DELETE CASCADE`.
- Prevent duplicate associations via the composite primary key.
- Deleting an image removes its tag associations; deleting a tag removes its associations and never deletes images.
- Add an index on `tag_id` (the composite primary key already covers the `image_id` prefix).

---

## 9. Image Metadata Table

Stores optional visual classification and extracted information.

### Proposed Schema

| Column | Type | Description |
|---|---|---|
| image_id | TEXT | Primary key and image reference |
| tone | TEXT | `dark` / `light` / `mixed` / `unknown` (lowercase) |
| dominant_color | TEXT | Dominant lowercase `#rrggbb` color (palette position 0); nullable until palette extraction |
| visual_theme | TEXT | Optional user-defined classification |
| design_scheme | TEXT | Optional design scheme |
| exif_json | TEXT | Optional extracted EXIF data (untrusted text) |
| metadata_updated_at | TEXT | Last metadata update (UTC ISO-8601) |

### Rules

- `image_id` references `images(id)` with `ON DELETE CASCADE`; one metadata row per image.
- `tone` is constrained to the lowercase domain `dark`, `light`, `mixed`, `unknown`. Unknown or unreliable classification must be stored as `unknown`. The current extraction uses Rec. 709 relative luma thresholds documented in `docs/TECHNICAL_ARCHITECTURE.md` (Phase 3 implementation notes).
- `dominant_color` equals the palette's position 0 color (lowercase `#rrggbb`) so there is one source of truth. It may be NULL only when no palette has been extracted yet; the import pipeline sets it from position 0.
- `visual_theme` and `design_scheme` are user-defined and never overwritten by automatic extraction.
- `exif_json` is stored as text and must not be interpreted as executable content or HTML.

### Important Distinction

Metadata has three origins:

**Automatically extracted**
- Resolution.
- File size.
- Format.
- MIME type.
- EXIF information when available.
- Dominant color.
- Tone when reliably determined.

**User-defined**
- Visual theme.
- Design scheme.
- Custom classifications.

**Optional future enhancements**
- More detailed visual classification.
- Automated image descriptions.

Do not require AI services for metadata extraction.

Tone and visual classifications should not be treated as infallible automatic facts.

---

## 10. Color Palettes Table

Stores the representative colors extracted from each image.

### Proposed Schema

| Column | Type | Description |
|---|---|---|
| image_id | TEXT | Associated image |
| position | INTEGER | Palette position |
| hex_color | TEXT | HEX color value |

### Rules

- Each palette contains up to 16 representative distinct colors: target 16 when the image has enough distinct colors; low-color images may contain fewer.
- `image_id + position` forms the composite primary key; positions are contiguous starting at 0.
- `image_id` references `images(id)` with `ON DELETE CASCADE`.
- Each color has a lowercase normalized `#rrggbb` HEX representation (constrained to valid hex format).
- Position determines display order and is deterministic.
- Position 0 is the dominant color and matches `image_metadata.dominant_color`.
- Colors are extracted locally and deterministically from a downsampled copy of the original; fully transparent pixels are excluded.
- Palettes can be regenerated without modifying original images.

The application should display the palette in the image detail inspector.

Users should be able to copy individual HEX values.

---

## 11. Application Settings Table

Stores local application preferences.

### Proposed Schema

| Column | Type | Description |
|---|---|---|
| key | TEXT | Primary key |
| value | TEXT | Setting value |
| updated_at | TEXT | Modification timestamp |

V1 settings:

- Last selected collection and folder.
- Explorer sidebar width.
- Last selected sort order.
- Gallery column preference where applicable.
- Thumbnail/preview preferences where applicable.
- Viewer preferences such as fit behavior.

Do not store the active Omarchy theme, a theme override, or a competing light/dark choice in this table. OmaMuse always follows the active Omarchy theme through the existing theme integration; Tokyo Night is only an automatic fallback.

Do not store schema migration state in this table; use `PRAGMA user_version` or the migration table.

---

## 12. Database Indexes

Create indexes for frequently accessed fields.

Recommended indexes:

### Images
- `collection_id`
- `folder_id`
- `is_favorite`
- `filename`
- `created_at`
- `format`
- `content_hash` (duplicate detection)

### Folders
- `collection_id`
- `parent_id`

### Tags
- Unique index on `name_normalized` (Unicode-safe case-insensitive lookup)

### Image Tags
- Composite primary key covers `image_id`
- `tag_id` (supports tag-based lookups)

### Metadata
- `tone`
- `dominant_color`
- `visual_theme`
- `design_scheme`

### Image Sets
- `image_sets`: `collection_id`, `folder_id`, `is_favorite`, `created_at`, `updated_at`
- `image_set_members`: composite primary key covers `set_id`; `UNIQUE(image_id)` covers reverse lookup and enforces one set per image
- `image_set_tags`: composite primary key covers `set_id`; `tag_id`

Facet queries union `image_metadata.visual_theme`/`design_scheme` with set-level values; tag counts include both image and set associations.

### Search

Consider SQLite FTS5 for searching:

- Filename.
- Title.
- Description.

Tag search and relational filtering should use appropriate indexed queries.

Avoid adding indexes without a clear query requirement.

---

## 13. Data Integrity

Enable SQLite foreign key enforcement.

Use transactions for operations involving multiple tables.

Examples:

### Import Image

1. Validate file content and compute `content_hash`.
2. Check for an existing image with the same hash. If found, skip by default and report the existing image ID.
3. Stage a copy of the original file inside the managed storage staging area.
4. Extract display metadata (EXIF orientation applied), tone and deterministic palette.
5. Generate a thumbnail and a viewer preview derivative.
6. Move the original and derivatives to their final storage keys.
7. In one transaction, insert the image record, metadata and palette rows.

If any step or transaction fails, remove the newly staged/final files and leave no partial database record.

### Delete Image

1. Confirm the deletion with the user.
2. Identify the image record, its managed original and derivatives.
3. Stage/move the managed files aside so they can be restored if a later step fails.
4. In one transaction, delete the image row (metadata, palette and tag links cascade).
5. Remove the staged files.
6. Clean up stale staging entries on startup or recovery.

Use a safe deletion sequence so a failed filesystem operation does not silently leave inconsistent data.

### Delete Collection or Folder

- Collections: refuse deletion while non-empty unless the user explicitly selects a destination collection to move images/folders into; then move in a transaction before deleting the collection.
- Folders: in a transaction, move images to the collection root (or chosen destination) and reparent or explicitly delete child folders per user choice.
- Never silently delete original image files when deleting organizational structures.

### Multi-Image Import / Set Operations

1. A single-file import follows the normal single-image import path and never creates a set.
2. A multi-file import imports each file through the normal safe pipeline (per-file metadata, palette, derivatives, duplicate skipping). If at least two images import successfully, one `image_sets` row and `image_set_members` rows are created in a transaction in selection order with the first image as cover; partial failures/duplicates are reported per item. If fewer than two import successfully, the imported image remains a normal single image.
3. Adding images to an existing set imports through the same pipeline into the set's collection/folder and appends new members in order; a linking failure cleans up the newly imported images.
4. Set mutations (rename/shared metadata/tags, cover, reorder, add, remove member, move, favorite) run in transactions and maintain membership positions, cover invariants and synced collection/folder values.
5. Deleting a set stages all member originals/thumbnails/previews in `tmp/`, deletes the set row and member image rows in one transaction, then removes the staged files; on any failure files are restored and the transaction rolls back.

---

## 14. Database Migrations

- Migration `1` (`initial_schema`, `src-tauri/src/database/migrations/0001_initial_schema.sql`) creates tables `collections`, `folders`, `images`, `tags`, `image_tags`, `image_metadata`, `color_palettes` and `app_settings` plus their base indexes.
- Migration `2` (`performance_indexes`, `0002_performance_indexes.sql`) adds `idx_images_updated_at`, `idx_images_file_size`, `idx_collections_sort_order` and `idx_folders_sort_order`.
- Migration `3` (`image_sets`, `0003_image_sets.sql`) adds `image_sets`, `image_set_members` and `image_set_tags` with their indexes. It is additive and preserves every existing single-image row. `migrations::LATEST_VERSION` is `3`.

Use versioned migrations.

Requirements:

- Track the current database schema version (`PRAGMA user_version` or a migrations table, not the settings table).
- Apply migrations when necessary.
- Preserve existing user data.
- Never silently recreate the database during application updates.
- Test migrations against an empty database and each existing database version.
- Back up the database before potentially destructive migrations.
- Enable foreign key enforcement on every database connection.

Avoid manual schema changes outside the migration system.

---

## 15. Future Cloud Synchronization Considerations

Cloud synchronization is explicitly outside V1.

However, the data model should preserve future compatibility.

Important requirements:

- Stable UUID identifiers.
- Relative storage references.
- Explicit creation and modification timestamps.
- Independent image metadata.
- Independent collection and tag identifiers.
- Versioned database migrations.
- Avoid relying on local filesystem paths as permanent identifiers.

Future synchronization may require additional fields:

- `sync_status`
- `deleted_at`
- `revision`
- `device_id`

These fields are not required for V1.

Do not add synchronization-specific complexity until synchronization is actually implemented.

---

## 16. Non-Negotiable Data Model Rules

1. SQLite is the structured data store.
2. Original images are stored in the filesystem.
3. Images have stable UUIDs.
4. Images belong to one primary collection.
5. Images can optionally belong to a nested folder.
6. Images can have multiple tags.
7. Tags are reusable across collections.
8. Collections and tags are independent organizational concepts.
9. Color palettes are stored separately.
10. Metadata is separated from image binaries.
11. All relationships must enforce referential integrity.
12. Database migrations are mandatory.
13. Deleting organizational structures must never silently delete original images.
14. Preserve future cloud synchronization compatibility without implementing it in V1.
15. Multi-image sets group ordered member images while keeping each image's technical metadata/files; shared set metadata is stored once on the set, never duplicated into member rows.

**The objective is a clean, relational and extensible data model that makes organizing thousands of visual references straightforward.**
