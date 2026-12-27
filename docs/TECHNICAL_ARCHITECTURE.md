# OmaMuse — Technical Architecture

## 1. Project Overview

OmaMuse is a local-first, Omarchy-exclusive desktop application for collecting, organizing and managing visual inspiration.

The application provides a Pinterest-style image library with collections, folders, tags, multi-image sets, metadata extraction and image inspection.

The initial release must operate entirely locally.

No backend server, account system, external API or cloud dependency is required for V1.

However, the architecture should allow future integration with self-hosted storage and cloud synchronization without requiring a complete application rewrite.

### Core architectural principles

- Local-first.
- Lightweight and efficient.
- Modular and maintainable.
- Clear separation of responsibilities.
- Minimal external dependencies.
- Offline operation.
- Future cloud extensibility.
- Native Omarchy integration.

---

## 2. Technology Stack

### Desktop Framework

**Tauri**

Responsibilities:
- Native desktop application runtime.
- Window management.
- Filesystem access through native capabilities.
- Communication between React and Rust.
- Native operating system integration.

Use the current stable Tauri release, after checking compatibility with the existing Omaflix implementation.

### Frontend

**React + TypeScript**

Responsibilities:
- Application interface.
- Navigation.
- Explorer sidebar.
- Masonry image gallery.
- Image detail viewer.
- Metadata inspector.
- Search and filtering.
- Collections and tag management.

Use functional React components and TypeScript throughout.

### Build Tooling

**Vite**

Responsibilities:
- Frontend development server.
- Application bundling.
- Development workflow.
- Production frontend builds.

### Styling

**Tailwind CSS + semantic CSS tokens**

Reuse Omaflix's existing styling architecture: Tailwind CSS v4 is wired through `@tailwindcss/vite`, while components use compact semantic CSS classes backed by CSS custom properties. Colors, borders, surfaces, focus and status states must come from the shared token layer generated from the active Omarchy theme.

Avoid introducing a second styling architecture or a separate utility-heavy design system. Do not add `backdrop-filter`; WebKitGTK 2.54 on the target machine was verified by Omaflix to consume excessive memory and crash with it.

### Omarchy Integration

Reuse Omaflix's verified, read-only theme implementation rather than recreating it:

- `src-tauri/src/omarchy.rs` — reads `~/.local/state/omarchy/current/theme.name` and `theme/colors.toml`, resolves colors through `omarchy-theme-color --file ... --all` with a direct-file fallback, caches by a revision string, and exposes `omarchy_palette` / `omarchy_theme_revision`.
- `src/features/settings/themeTokens.ts` — pure palette-to-CSS-token mapping with contrast guard. Keep the same token names as Omaflix.
- `src/features/settings/useTheme.ts` — applies tokens, polls the cheap revision (2.5 s) and refreshes on focus/visibility.
- Font resolution: resolve the configured Omarchy monospace font through fontconfig (`fc-match monospace -f '%{family}\n'`, first comma-separated family) in a read-only Rust command, apply it to a CSS font token, and fall back to the JetBrainsMono Nerd Font / JetBrains Mono family stack. Refresh on focus and when font config changes.
- OmaMuse always follows the active Omarchy theme. Tokyo Night is only the automatic fallback when Omarchy state is absent/unreadable/invalid. No in-app theme picker or persisted theme override in V1.
- Read-only only: never write to Omarchy configuration or use elevated privileges.

### Native Backend

**Rust**

Responsibilities:
- Filesystem operations.
- Image importing.
- Image metadata extraction.
- Thumbnail generation.
- Color palette extraction.
- SQLite access.
- Native desktop operations.

Rust should expose clearly defined application commands to the React frontend.

### Database

**SQLite**

Responsibilities:
- Image records.
- Multi-image sets, ordered set membership, shared set metadata/tags and cover selection.
- Collections.
- Folder hierarchy.
- Tags.
- Image-tag and set-tag relationships.
- Favorites.
- Image metadata.
- Color palettes.
- Application settings.

SQLite is the primary structured data store for V1.

---

## 3. High-Level Architecture

The application should follow a layered architecture.

### Layer 1 — Presentation

React + TypeScript.

Contains:
- Application shell.
- Navigation rail.
- Explorer sidebar.
- Masonry gallery.
- Image cards.
- Image viewer.
- Metadata inspector.
- Dialogs and menus.
- Search and filters.

The presentation layer must not directly manipulate the database or filesystem.

### Layer 2 — Application Services

Responsible for coordinating application operations.

Examples:
- Image import service.
- Image library service.
- Image set service (membership, cover, order, shared metadata, dissolve/delete).
- Collection service.
- Folder service.
- Tag service.
- Search service.
- Metadata service.

These services should expose clear operations to the frontend through Tauri commands.

### Layer 3 — Infrastructure

Rust-based infrastructure.

Contains:
- Filesystem adapter.
- SQLite repository.
- Image processing utilities.
- Thumbnail generation.
- Color extraction.
- Native operating system integration.

### Layer 4 — Storage

V1 storage consists of:

- Local SQLite database.
- Application-managed image library.
- Thumbnail and preview cache.

The storage implementation should be isolated from the frontend and application business logic.

---

## 4. Frontend Architecture

Organize the React application by feature rather than putting all components into a single directory.

Suggested structure:

```text
src/
├── app/
│   ├── App.tsx
│   ├── router.tsx
│   └── providers/
│
├── components/
│   ├── layout/
│   ├── navigation/
│   ├── explorer/
│   ├── gallery/
│   ├── image-viewer/
│   ├── metadata/
│   ├── search/
│   ├── dialogs/
│   └── ui/
│
├── features/
│   ├── images/
│   ├── collections/
│   ├── folders/
│   ├── tags/
│   ├── favorites/
│   └── settings/
│
├── hooks/
├── services/
├── stores/
├── types/
└── utils/
```

This is a proposed organization, not a requirement to create every directory immediately.

Keep components focused and reusable.

Avoid excessively large components that combine unrelated responsibilities.

### State Management

Use React state for local component interactions.

Introduce a lightweight global state solution only where shared application state requires it.

Potential shared state:
- Selected collection.
- Selected folder.
- Active image.
- Gallery filters.
- Sidebar state.
- Application preferences.

Avoid introducing unnecessary state-management dependencies.

Keep theme/font state isolated in the retained Omaflix theme layer. Components consume semantic CSS custom properties rather than palette values directly, so no component needs to know whether colors came from Omarchy or the Tokyo Night fallback.

---

## 5. Rust Backend Architecture

Suggested structure:

```text
src-tauri/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── error.rs
│   ├── state.rs
│   ├── omarchy.rs
│   │
│   ├── commands/
│   │   ├── images.rs
│   │   ├── collections.rs
│   │   ├── folders.rs
│   │   ├── tags.rs
│   │   ├── search.rs
│   │   └── settings.rs
│   │
│   ├── services/
│   │   ├── image_service.rs
│   │   ├── metadata_service.rs
│   │   ├── thumbnail_service.rs
│   │   ├── set_service.rs
│   │   └── color_service.rs
│   │
│   ├── database/
│   │   ├── connection.rs
│   │   ├── migrations/
│   │   └── repositories/   (incl. image_sets.rs)
│   │
│   ├── storage/
│   │   ├── mod.rs
│   │   └── local_storage.rs
│   │
│   └── models/
│
└── Cargo.toml
```

The structure should evolve with the application.

Do not create empty abstractions or unnecessary modules before they are needed. Add a small serializable application error type (`error.rs`) and shared state (`state.rs`, holding the storage provider and database handle) when those are first needed. Keep `omarchy.rs` as the reused read-only theme/font adapter.

### Tauri Commands

Use Tauri commands as the interface between React and Rust.

Examples:

- `import_images`
- `list_images` (filters/search/sort/pagination with total count)
- `get_image_details`
- `update_image_metadata`
- `delete_image`
- `export_image`
- `get_image_set_details`
- `update_image_set_details`
- `rename_image_set`
- `set_image_set_cover`
- `reorder_image_set`
- `remove_image_from_set`
- `delete_image_set`
- `set_image_set_favorite`
- `move_image_set`
- `add_images_to_set`
- `get_collections`
- `create_collection`
- `get_folders`
- `create_folder`
- `get_tags`
- `create_tag`
- `search_images`
- `get_image_palette`
- `get_settings` / `set_settings`

Commands should have clear input and output types, return serializable errors, and must not trust filesystem paths supplied by the frontend. Keep filesystem and database operations out of React components.

Long-running or CPU-bound operations (image decoding, derivative generation, palette extraction, bulk import, database queries) must run outside the UI thread (for example via `spawn_blocking` or a bounded background worker). SQLite access should be wrapped safely in shared state with foreign keys enabled, WAL mode and a busy timeout; multi-step operations use transactions.

---

## 6. Local Filesystem Architecture

Images should be stored locally in an application-managed library.

Use the operating system's appropriate application data directory rather than hardcoding a home-directory path. With Tauri identifier `dev.omamuse.app`, this resolves under `~/.local/share/dev.omamuse.app/`. Use Tauri's `app_data_dir()` API rather than assuming `$HOME` layout.

Structure:

```text
~/.local/share/dev.omamuse.app/
├── database/
│   └── omamuse.db
│
├── library/
│   └── images/
│       ├── <image-id>.jpg
│       ├── <image-id>.png
│       └── ...
│
├── thumbnails/
│   └── <image-id>.webp
│
├── previews/
│   └── <image-id>.webp
│
├── cache/
│   └── ...
│
└── tmp/          (staging for imports and safe deletion)
```

Thumbnails and previews are regenerable local derivatives; originals are preserved untouched. Backups need the database and originals; missing derivatives can be regenerated.

Relative storage keys use the documented namespaces: database `storage_key` values look like `images/<image-id>.<ext>` and resolve physically to `library/images/<image-id>.<ext>`; derivatives resolve to `thumbnails/<image-id>.webp` and `previews/<image-id>.webp`. The Phase 2 `LocalStorageProvider` validates keys as `<namespace>/<filename>`, rejects traversal/absolute paths/symlinks and never resolves database or temp files.

### Image Importing

When importing an image:

1. Validate the selected file by content (magic bytes/decodability), not only extension.
2. Compute a content hash (SHA-256 or BLAKE3) and check for an existing image with the same hash. Duplicate imports are skipped by default and reported with the existing image ID.
3. Stage a copy of the original into managed storage; generate a unique internal image ID.
4. Extract metadata (applying EXIF orientation to displayed dimensions) and EXIF information.
5. Generate a thumbnail and a preview derivative.
6. Extract a deterministic representative color palette and tone.
7. Atomically move the original and derivatives into their final storage keys.
8. In one transaction, insert the image record, metadata and palette rows into SQLite.
9. For a multi-file selection that imports at least two images, create one set in selection order (first image as cover) and add members; single-file imports skip this step entirely.

The import process should handle errors safely.

Avoid leaving incomplete database records or orphaned files when an import fails; clean up staged/final files on any failure and bound concurrency for bulk imports.

### Local Image Delivery

The WebView must not read arbitrary filesystem paths. Serve managed originals/derivatives through a narrow, validated path:

- Preferred: a custom Tauri URI protocol (for example `omamuse://thumb/<id>`, `omamuse://preview/<id>`, `omamuse://original/<id>`) that resolves the image ID and variant through the storage provider and streams the file.
- Alternative: Tauri's asset protocol with scope limited strictly to the managed library directory.

Update the Content Security Policy `img-src` to allow the chosen local scheme (and no remote image hosts). Keep paths and storage keys out of React; the frontend only references stable image IDs and variants.

### Image Storage Rules

- Preserve original image quality.
- Never overwrite the original image during thumbnail generation.
- Store thumbnails separately.
- Keep image references independent of absolute filesystem paths.
- Use unique image identifiers.
- Support common image formats.
- Handle unsupported or corrupted images gracefully.

### Supported Formats

Initially support common formats:

- JPEG / JPG
- PNG
- WebP
- GIF (static preview initially)
- AVIF, if supported by the selected image-processing libraries.

Additional formats can be considered later.

---

## 7. Image Processing

All image processing should happen locally.

### Metadata Extraction

Extract available information such as:

- Width.
- Height.
- Aspect ratio.
- File size.
- File format.
- MIME type.
- Available EXIF metadata.

Do not require external APIs.

### Thumbnail and Preview Generation

Generate optimized derivatives for the masonry gallery and integrated viewer.

Requirements:
- Preserve aspect ratio.
- Avoid loading full-resolution originals into the gallery.
- Use appropriate thumbnail dimensions (sized for typical masonry column widths, with sharp rendering on HiDPI displays).
- Generate a separate viewer-sized preview derivative so huge originals are not decoded by default in the viewer.
- Store derivatives separately from originals (WebP recommended).
- Cache/regenerate derivatives when missing; never modify originals.
- Avoid regenerating thumbnails unnecessarily.

### Color Palette Extraction

Use a deterministic local algorithm.

Extract up to 16 representative distinct colors from each image (targeting 16 when the image has enough distinct colors; fewer for low-color images).

- Run on a downsampled copy; exclude fully transparent pixels.
- Use fixed sampling/quantization settings and deterministic ordering.
- Store the resulting palette in SQLite, with position 0 as the dominant color.
- Store tone as `dark`, `light`, `mixed` or `unknown` using documented luminance thresholds.

The implementation should be reasonably lightweight and avoid unnecessary processing of full-resolution images.

### Image Performance

- Load thumbnails lazily.
- Avoid decoding all original images simultaneously.
- Cache frequently accessed previews.
- Perform expensive processing outside the main UI thread.
- Provide clear loading and error states.

### Phase 3 Implementation Notes (as built)

- **Validation / formats:** content-detected via `image::ImageReader::with_guessed_format`; enabled codecs are JPEG, PNG, WebP and GIF (first frame; static preview). AVIF is recognised and rejected with an explicit unsupported message (`image` is built without the AVIF feature). No external binaries (ImageMagick/ffmpeg) are used.
- **Safety limits:** maximum file size 200 MiB, maximum 80,000,000 pixels, maximum 30,000px per side, and a 768 MiB decoder allocation cap; oversized/corrupt files fail individually with a readable report message.
- **Content hash:** streaming BLAKE3 over the original bytes; duplicates are skipped by default and reported with the existing image ID.
- **Import pipeline (`services/image_service.rs`):**
  1. Validate file metadata/size, hash and duplicate check.
  2. Detect format/header dimensions, read EXIF (including orientation) and decode with limits; apply orientation to the in-memory image.
  3. Extract palette/tone and generate derivative bytes; drop full-resolution image.
  4. Generate UUID; stage original into `tmp/`; commit original to `library/images/<uuid>.<ext>`.
  5. Atomically store thumbnail and preview WebP derivatives.
  6. Insert image + metadata + palette in one SQLite transaction using non-transactional internal repository helpers (so outer transactions compose correctly).
  7. On any failure after staging/commit, best-effort cleanup removes derivatives, committed original and staged temp; the DB transaction rolls back. Startup also cleans stale `tmp/` files.
- **Default destination:** an explicit collection ID (validated) or the on-demand `Unsorted` collection.
- **Derivatives:** WebP lossy encoding through the `webp` crate/libwebp; thumbnail max edge 512px at quality 80, preview max edge 2048px at quality 84; aspect ratio preserved, never upscaled; alpha preserved when present.
- **Palette/tone (`services/color_service.rs`):** sample at max edge 128px (unless already smaller), exclude fully transparent pixels, bucket 5-bit RGB into a deterministic `BTreeMap`, median-cut into at most 16 boxes, weighted-average each box to lowercase `#rrggbb`, deduplicate, sort by pixel share descending then RGB/hex for deterministic tie-breaks; position 0 is dominant. Tone uses Rec. 709 relative luma: dark fraction (<51) ≥ 0.55 => `dark`; light fraction (>204) ≥ 0.55 => `light`; both ≥ 0.15 => `mixed`; otherwise mean luma < 102 => `dark`, > 153 => `light`, else `mixed`; no opaque pixels => `unknown`.
- **Regeneration:** `regenerate_palette` re-extracts palette/tone from the managed original while preserving user classification fields; `regenerate_derivatives` recreates thumbnail/preview. Both leave originals untouched.
- **Commands / frontend:** `import_images`, `regenerate_image_palette`, `regenerate_image_derivatives` run on blocking worker threads via `spawn_blocking`. Frontend uses `@tauri-apps/plugin-dialog` (permission `dialog:allow-open`) for the multi-file picker and Tauri webview `onDragDropEvent` for drop paths; per-file results are shown in an import summary panel.

### Phase 4 Implementation Notes (as built)

- **Asset protocol (`protocol.rs`, `services/asset_service.rs`):** custom Tauri URI scheme registered as `omamuse`; on Linux the WebView requests `omamuse://localhost/<variant>/<image-id>` where variant is `thumb`/`thumbnail`, `preview` or `original`. Only the variant name and a validated UUID are accepted; paths are resolved from the database/storage provider, never from URL paths. Responses set content type (`image/webp` for derivatives, stored MIME for originals), length and `Cache-Control: public, max-age=3600`. CSP `img-src` includes `omamuse:`; no remote image hosts or broad asset protocol scope.
- **Library service (`services/library_service.rs`) and commands (`commands/library.rs`):**
  - `list_collections` / `create_collection` / `rename_collection` / `move_collection` (reorder up/down, normalizing sort_order) / `delete_collection` (delete only when empty; Conflict otherwise).
  - `list_folders` / `create_folder` / `rename_folder` / `move_folder` / `delete_folder` (folder delete moves images to collection root and reparents children via existing repository behavior).
  - `list_library_images(query: GalleryQuery)` with scopes `all`, `favorites`, `collection` (all images in collection) and `folder` (recursive folder subtree via SQLite recursive CTE); returns `GalleryImage` cards joined with metadata tone/dominant color, ordered `created_at DESC, id ASC`, with `limit` clamped 1–200 (default 60), `offset` clamped ≥ 0, and total count.
  - `set_image_favorite` and `move_image` (validates destination collection and same-collection folder) return updated `GalleryImage`.
  - Summaries include recursive folder counts (computed in Rust over folder adjacency with cycle guard) and collection totals.
- **Frontend library:**
  - `useExplorerData` loads collections and caches folder lists per expanded collection; tracks expanded collections/folders and error state. Refresh after imports, moves and organization changes.
  - `ExplorerSidebar` renders All images/Favorites, collections with counts, nested folders, plus buttons and context menus (collection menu includes Move up/Move down); collection/folder dialogs use a shared `Dialog` with Escape/scrim dismiss and focus handling; actions use `ContextMenu`.
  - `Gallery` queries paged images, resets on query/refresh changes, renders skeleton/error/empty states, uses `ResizeObserver` for responsive column count (min column width 270px, gap 12px, horizontal padding 28px), distributes cards to the shortest column using stored dimensions + estimated caption height (no image measurement/backfill layout shift), lazy-loads thumbnails with `loading="lazy"`/`decoding="async"`, and paginates with `IntersectionObserver` (600px root margin) plus a Load more fallback. A request-id guard drops stale responses.
  - `ImageCard` shows thumbnail (fallback icon on error), tone badge when known, title/filename, resolution/dominant color, favorite toggle (always visible when favorited), selection state, hover actions and context menu (favorite, Move to…).
  - `MoveImageDialog` loads collections and the selected collection's folder tree, supports collection root or nested folder destination, and surfaces API errors.
  - Gallery mutations refresh only what changed: favorites update in place (removed from Favorites view when unfavorited); moves reload the current gallery and refresh explorer counts.
  - Selection, collection/folder navigation, dialogs and context menus are keyboard-accessible; no `backdrop-filter` is used.

### Phase 5 Implementation Notes (as built)

- **Models/commands:** `ImageDetails` (joined image + collection/folder names + metadata + tag summaries + palette), `TagSummary`, `UpdateImageDetailsInput`; commands `get_image_details`, `update_image_details`, `delete_image`, `export_image` in `commands/images.rs`, running via `spawn_blocking`.
- **`get_image_details`:** reads the image, collection, optional folder, metadata (falling back to `unknown`/empty if absent), palette ordered by position and tag summaries ordered by normalized name. `storageKey` is the library-relative path; absolute filesystem paths are not sent to the frontend.
- **`update_image_details`:** runs in one transaction; updates title/description (trimmed; blank clears), preserves automatic tone/dominant color/EXIF while updating visual theme/design scheme, normalizes/deduplicates tag names (ignoring blanks), reuses or creates tags, and replaces image-tag links via the non-transactional `tags::set_for_image_with_conn` helper.
- **`delete_image`:** resolves the managed original, thumbnail and preview; renames existing files into `tmp/` (restoring all already-staged files if any rename fails); deletes the DB row in a transaction; removes staged files on success or restores them if the database delete fails. Tag rows themselves remain; original source files outside managed storage are never touched.
- **`export_image`:** copies the managed original to a user-selected destination, rejecting empty paths, directories, missing parent directories and attempts to overwrite the managed original itself. The destination comes from the native save dialog (`@tauri-apps/plugin-dialog`, capability `dialog:allow-save`).
- **Viewer UI (`features/library/Viewer.tsx`):** rendered via `createPortal` to `document.body` as a fixed full-window overlay (`role="dialog"`, `aria-modal`), grid with main stage + 360px inspector. Fetches details on open/navigation; image uses `preview` variant by default and `original` in full-resolution mode; keyboard handling covers Escape, ArrowLeft/ArrowRight, and Enter (when focus is not on an interactive control) toggling full resolution. Navigation wraps across the loaded gallery items and requests another page when near the end; closing restores focus to the originating card via `data-image-id`. Dialogs open inside the viewer suppress viewer shortcuts.
- **Inspector:** independently scrolling section with copyable fact rows (click-to-copy with per-row check feedback and title tooltips), favorite toggle, tag chips, and palette swatches (hover/focus reveals HEX; click copies with `Copied #RRGGBB` feedback). Footer actions: Export, Open Full/View Fit, Edit, Delete. Edit uses `EditMetadataDialog`; Delete uses `ConfirmDialog`.
- **Write paths from the viewer:** favorite toggling updates the gallery item (and closes the viewer/removes the item when unfavorited inside the Favorites view); metadata edits update inspector details and the matching gallery card; deletion removes the card, updates counts via the existing explorer refresh callback, and closes the viewer.

### Phase 6 Implementation Notes (as built)

- **Query shape:** `GalleryQuery` now carries `filters: GalleryFilters` (`search`, `format`, `tone`, `dominantColor`, `visualTheme`, `designScheme`, `minLongEdge`, `tagId`) and `sort: GallerySort` (`recent` default, `modified`, `filename`, `dimensions`, `size`). Scope remains `all` / `favorites` / `collection` / `folder` and combines with filters.
- **Search:** whitespace-separated terms; each term must match title, filename, description or tag name (`name_normalized`) using bound `LIKE ? ESCAPE '\'` patterns; `%`, `_` and `\` are escaped in Rust. Terms are ANDed; multiple fields/tags are ORed per term. ASCII case-insensitive via SQLite LIKE; tag matching uses Unicode-lowercased normalized names. FTS5 is intentionally not introduced yet; current query uses a JOIN to `image_metadata` and an `EXISTS` subquery for tags, all parameterized.
- **Filters:** format compared case-insensitively (`UPPER(i.format) = UPPER(?)`); tone matched against `COALESCE(m.tone,'unknown')`; dominant color normalized via `normalize_hex_color` and matched exactly; visual theme/design scheme matched `COLLATE NOCASE`; resolution uses `MAX(i.width, i.height) >= ?`; tag uses `EXISTS` on `image_tags`; invalid color returns `InvalidInput`. All conditions are ANDed; sort order is selected from a fixed whitelist of SQL fragments (never raw user SQL).
- **Facets/tags:** `images::filter_facets` returns distinct formats/tones/dominant colors/visual themes/design schemes; `tags::list_with_counts` returns tags with image association counts. Commands `get_filter_facets`, `list_tags`, `create_tag`, `rename_tag`, `delete_tag` added to `commands/library.rs`.
- **Frontend:** `App` owns search, `LibraryFilterState`, sort and facets refresh key; `useDeferredValue` debounces search passed to the gallery; `useFacets` loads facets and tags and refreshes after imports, moves, deletes, tag edits and metadata edits. `FilterBar` renders compact selects (current values preserved as options if facets refresh), sort select, and Clear filters. `ExplorerSidebar` adds a Tags section (counts, create/rename/delete menu, active tag toggle) and a footer with active filter count/Clear. `EditMetadataDialog` loads existing tags as toggleable suggestion chips alongside the comma-separated input.
- **Empty/error states:** when search/filters yield no results, the gallery shows "No matching images" with Clear filters. Tag deletion clears an active tag filter, refreshes facets and gallery, and never deletes images.

### Phase 7 Implementation Notes (as built)

- **Migration 2 (`performance_indexes`):** adds `idx_images_updated_at`, `idx_images_file_size`, `idx_collections_sort_order`, `idx_folders_sort_order`. `migrations::LATEST_VERSION = 2`. Upgrading an existing v1 database creates a `omamuse.backup-v1-<timestamp>.db` snapshot before applying migration 2; the upgrade path is tested end-to-end with legacy data preservation.
- **Performance evidence:** `tests/phase7.rs` seeds 1,000 images with varied formats, dimensions, sizes, tones, colors, themes, schemes and tags in one transaction and runs pagination, search, filter combinations, favorites, tag/resolution filters and every sort mode. Observed ~146ms seeding and ~34ms for the query suite; correctness assertions cover totals and ordering.
- **Theme contrast polish:** `themeTokens.ts` now exports `contrastRatio` and lifts `--muted` toward `--text` in 15% steps until it reaches ≥3:1 against both `--bg` and `--bg-deep`, preserving the palette hue. `--muted-2` derives from the adjusted muted token. Verified against a light fixture (`catppuccin-latte` palette via `OMAMUSE_OMARCHY_STATE_DIR`, no Omarchy config changes).
- **Viewer/filter robustness:** `Gallery` keeps an independent `viewerImage` snapshot; metadata edits update both the gallery item and viewer snapshot, and when search/filters are active the gallery reloads behind the open viewer (viewer stays open; navigation falls back if the current image no longer matches).
- **Keyboard/accessibility polish:** App shortcuts `/`, `Ctrl+F`, `Ctrl+O` (import), `Ctrl+,` (settings), suppressed while modal dialogs/viewer are open; viewer Escape/Left/Right/Enter; `ContextMenu` focuses its first enabled item and supports ArrowUp/ArrowDown/Home/End/Escape; filter bar wraps on narrow windows instead of horizontal overflow; image-card handler props are stable for `React.memo`.
- **Frontend tests:** Vitest 5 (dev dependency) with Node environment and `react-dom/server` rendering; tests for `formatFileSize`, `imageUrl`, `FilterBar`, `ImportSummary` and `themeTokens` (`npm test`).

### Multi-Image Sets Implementation Notes (as built)

- **Migration 3 (`image_sets`, `0003_image_sets.sql`):** additive tables `image_sets` (shared title/description/visual theme/design scheme/favorite, collection/folder, required `cover_image_id` with `ON DELETE RESTRICT`, timestamps), `image_set_members` (composite PK `(set_id, image_id)`, `UNIQUE(image_id)`, `UNIQUE(set_id, position)`, cascading set/image FKs) and `image_set_tags` (composite PK, cascading FKs) plus indexes. `migrations::LATEST_VERSION = 3`; existing single-image rows are untouched and pre-upgrade backups are created automatically.
- **Repositories/services:** `database/repositories/image_sets.rs` handles set rows, membership order (two-phase position rewrite avoiding UNIQUE collisions), cover/favorite/move/details/tags; `services/set_service.rs` implements details, transactional metadata/tag editing, rename, cover, reorder, add-imported, member removal (detach for >=3, dissolve + metadata/tag/favorite inheritance for 2), safe whole-set deletion with staged file restore on DB failure, set favorite/move. `image_service` exposes safe file-staging helpers, guards member-level delete/update, supports `import_files_with_title` (multi-file grouping after normal per-file import) and `import_files_into_set` (append to existing set, cleanup on linking failure). Direct member favorite/move/delete/update is refused with `Conflict`.
- **Set-aware gallery query:** a `cards` CTE unions standalone images (no membership) with sets presented via cover image (member count, set shared metadata, cover technical fields). Pagination/totals count cards (one per set). Search matches set title/description/set tags plus member filenames; technical filters (format/tone/dominant color/resolution) require a single standalone image or member image to satisfy the active combination; visual theme/design scheme use set shared fields; tag filters use `image_set_tags` for sets and `image_tags` for standalone images. Facets union image metadata + set theme/scheme; tag counts include set tags. Folder deletion clears `image_sets.folder_id` and member image `folder_id`.
- **Import UI:** `useImageImport` imports single files immediately as before; multi-file selections are held in `pendingPaths` and `ImportSetDialog` shows selection count, file list and optional title before calling `import_images` with `setTitle`. `ImportSummary` reports when a set was created; `ImportReport.setId` carries the new set ID.
- **Gallery/cards:** `GalleryImage` now includes `kind` (`image`/`set`), `coverImageId` and `imageCount`. `ImageCard` uses the cover image ID for its thumbnail; sets show only a subtle stacked-image badge with count and a set meta line, while single-image cards remain unchanged. Set card context menu adds Rename set, Manage set and Delete set (confirmed); favorite/move call set commands; move dialog handles sets. Gallery updates set card fields from returned set details.
- **Viewer:** `Viewer.tsx` preserves the existing single-image viewer as `SingleImageViewer`; `SetViewer` fetches `ImageSetDetails`, displays one member at a time with prev/next arrows, `1 / N` position indicator, clickable thumbnail strip, Left/Right keys, horizontal wheel/shift-wheel and touch swipe navigation, and separates shared **Set** inspector facts/tags from **Current image** facts/palette. Actions: Export current image, Open Full, Edit shared set metadata (`EditSetMetadataDialog`), Manage set (`ManageSetDialog`), Remove current image from set (confirmed; kept as single), Delete set (confirmed). `ManageSetDialog` handles rename, cover, reorder, remove with inline confirmation, add images via native picker, and delete set with inline confirmation.
- **Tests:** `src-tauri/tests/image_sets.rs` covers single vs multi import, order/cover/metadata, one-card-per-set gallery, search/filter/facets/tags, favorite/move, cover/reorder/add/remove/dissolve/delete with file cleanup/DB-failure restore, member-op guards, folder survival and v2→v3 migration preservation. Frontend tests cover carousel index wrap/reorder helpers, set/single `ImageCard` rendering, `ImportSetDialog` selection count/title and `ImportSummary` set notice.

---

## 8. Database Architecture

SQLite is the primary database for V1.

Use versioned database migrations.

Omaflix has no database implementation to reuse. Recommended implementation: `rusqlite` with the `bundled` feature (reproducible SQLite build, no reliance on system headers/runtime) plus a small migration mechanism (`rusqlite_migration` or embedded migration SQL tracked with `PRAGMA user_version`). Enable `PRAGMA foreign_keys = ON` on every connection, use WAL mode and a busy timeout, and apply migrations in a transaction with a backup before upgrades. The concrete schema constraints are defined in `DATA_MODEL.md`.

### Database Responsibilities

Store:
- Image metadata.
- Collections.
- Folders.
- Tags.
- Favorites.
- Color palettes.
- User-defined descriptions.
- Application settings.

Do not store binary image files directly in SQLite.

Store their identifiers and relative storage references instead.

### Database Requirements

- Enable appropriate SQLite constraints.
- Use transactions for multi-step operations.
- Add indexes for frequently queried fields.
- Support database migrations.
- Avoid blocking the interface during database operations.
- Provide a strategy for database backup and recovery.

The detailed database schema is defined in `DATA_MODEL.md`.

---

## 9. Storage Abstraction and Future Cloud Readiness

This is an important architectural consideration.

Although V1 is entirely local, avoid coupling the application directly to a single physical storage implementation.

Introduce a lightweight storage interface.

Conceptually:

```text
StorageProvider
    |
    ├── LocalStorageProvider (V1)
    |
    └── CloudStorageProvider (Future)
```

The initial implementation only requires LocalStorageProvider, rooted at the Tauri application data directory (or cache/tmp subdirectories as appropriate).

The interface should cover operations such as:

- Import/stage file (copy only; never move or overwrite).
- Store and retrieve derivatives (thumbnail/preview).
- Resolve an image reference for local delivery (`id + variant` -> validated path/stream) and check availability.
- Delete managed files safely.
- Clean up staging/temporary files.

Keep the trait lightweight and synchronous for local filesystem operations performed inside blocking workers; add cloud-specific complexity only when sync is actually designed and implemented.

### Important Design Rules

- Store relative storage references in SQLite; never absolute paths.
- Use stable image IDs and validate every resolved key against the managed root (prevent path traversal and symlink escape).
- Keep storage operations behind a defined interface.
- Keep image metadata separate from physical image files.
- Avoid assuming every image always exists in a specific local directory.
- Do not expose arbitrary filesystem paths or broad asset-protocol access to the WebView.

Do not implement cloud synchronization in V1.

Do not introduce a remote backend, authentication, synchronization queues or cloud SDKs prematurely.

Future cloud functionality will require additional synchronization and conflict-resolution architecture.

---

## 10. Search and Filtering

Search should work entirely locally.

Implement search against SQLite.

Support:
- Image title.
- Filename.
- Description.
- Tags.
- Collection.
- Image format.
- Resolution.
- Tone.
- Dominant color.
- Visual theme.
- Design scheme.

Consider SQLite FTS5 if it provides a useful improvement for full-text search.

Use database indexes for frequently queried fields.

Avoid loading the entire image library into React just to perform filtering.

---

## 11. Security and Reliability

OmaMuse is a local desktop application, but filesystem operations must still be handled carefully.

Requirements:

- Validate imported file types by content and handle corrupt/oversized images with dimension/memory limits.
- Avoid trusting filenames or paths supplied by the frontend; validate and canonicalize dropped/picked files in Rust.
- Prevent path traversal and symlink escape when resolving storage keys.
- Restrict filesystem access to the operations required by the application.
- Use Tauri's capability and permission model with minimal permissions (`core:default` plus only the specific dialog/opener permissions needed; prefer official dialog capabilities for file picker/export).
- Keep the CSP restrictive: no remote hosts; allow only the local scheme used for managed image delivery, IPC and inline styles required by the UI.
- Avoid executing arbitrary shell commands; never interpolate user-controlled paths or metadata into commands.
- Handle database errors gracefully.
- Avoid exposing unrestricted filesystem access to the frontend.
- Protect original image files from accidental modification.
- Do not launch external programs for viewing images in V1 (`Open Full` is in-app). `Export` writes a copy to a user-chosen destination via a dialog.

Never assume an imported image is valid merely because its extension is supported. Also avoid `backdrop-filter` in UI styling due to the verified WebKitGTK 2.54 crash/memory issue.

---

## 12. Performance Requirements

OmaMuse should remain responsive with a substantial local image library.

Architectural priorities:

- Thumbnail-based gallery rendering.
- Lazy loading.
- Efficient SQLite queries.
- Indexed search.
- Background image processing.
- Limited memory usage.
- Efficient image caching.
- Avoid unnecessary React re-renders.

Do not optimize prematurely, but establish an architecture that supports growth.

---

## 13. Testing Strategy

Use automated tests where appropriate.

### Rust Tests

Test:
- Image import operations.
- Filesystem operations.
- Metadata extraction.
- Thumbnail generation.
- Color extraction.
- Database repositories.
- Database migrations.
- Storage operations.

### Frontend Tests

Test:
- Component behavior.
- Gallery interactions (including set card badges/cover usage).
- Collection navigation.
- Tag management.
- Search and filters.
- Image viewer and set carousel navigation.
- Metadata editing/import set dialog.

### Integration Tests

Verify:
- Complete image import workflow.
- Database and filesystem consistency.
- Image deletion.
- Application restart and data persistence.
- Operation without network connectivity.

---

## 14. Future Development Considerations

These features are explicitly outside V1.

Potential future extensions:

- Self-hosted cloud storage.
- VPS synchronization.
- Multiple desktop devices.
- Synchronization conflict resolution.
- Remote image access.
- Cloud backups.
- Optional account management.

The architecture should make these additions possible without implementing them prematurely.

---

## 15. Non-Negotiable Architecture Rules

1. V1 must work entirely offline.
2. No backend server is required.
3. No external API dependency.
4. React handles presentation.
5. Rust handles native operations.
6. SQLite stores structured application data.
7. Original images live in the local filesystem.
8. Thumbnails and caches are stored separately.
9. Image processing happens locally.
10. Storage operations must be isolated behind a lightweight abstraction.
11. Use database migrations.
12. Reuse Omaflix infrastructure where appropriate, including its verified Omarchy theme adapter.
13. Always follow the active Omarchy theme; Tokyo Night is only an automatic fallback and there is no in-app theme override in V1.
14. Use the configured Omarchy monospace font resolved via fontconfig, with the JetBrains Mono family fallback.
15. Avoid unnecessary dependencies and overengineering.
16. Preserve future cloud-storage extensibility.

**The objective is a lightweight, maintainable local desktop application with a clean separation between frontend, native operations, database and storage.**
