# OmaMuse

**A native Omarchy visual inspiration library.**

**Current release:** v1.0.0 · [Installation, backup & release notes](docs/INSTALL.md)

OmaMuse is a local-first desktop application designed exclusively for [Omarchy](https://omarchy.org/).

Inspired by Pinterest and modern visual asset managers, OmaMuse provides a beautiful and efficient environment for collecting, organizing and exploring visual inspiration.

Whether it's UI designs, web interfaces, typography, interior design, architecture or photography, OmaMuse keeps all your visual references organized in one place. Related references can be grouped into **multi-image sets** that appear as one gallery card and open in a carousel viewer.

**Post-v1 feature — Multi-image sets** is implemented on schema v3 (see `docs/ROADMAP.md`, `docs/PRODUCT_SPEC.md`, `docs/DATA_MODEL.md`).

![OmaMuse main window](screenshots/main.png)

## Philosophy

- **Omarchy-native:** Designed specifically for the Omarchy ecosystem, respecting its active theme, typography and visual conventions.
- **Local-first:** Your images and data remain on your computer. No accounts, remote servers or cloud dependencies.
- **Simple and efficient:** A lightweight visual library focused on collecting and organizing inspiration without unnecessary complexity.

## Development Status

**Phase 0 — Project Discovery and Architecture Review:** complete (see `docs/`).

**Phase 1 — Project Foundation:** implemented.

- Tauri 2 + React + TypeScript + Vite + Tailwind foundation with the Omaflix-proven configuration.
- Reused Omaflix read-only Omarchy theme adapter, palette-to-token mapping and polling hook.
- Active Omarchy monospace font resolved through fontconfig; JetBrainsMono Nerd Font / JetBrains Mono fallback.
- Application shell: navigation rail, collapsible explorer sidebar, toolbar/search, empty library and favorites views, settings appearance view, compact status bar.

**Phase 2 — Database and Local Storage Foundation:** implemented.

- SQLite via `rusqlite` (bundled) with consistent connection pragmas (foreign keys, WAL, busy timeout).
- Versioned migration system (`PRAGMA user_version`) with transactional migrations, failure rollback tests and pre-upgrade backup snapshots via `VACUUM INTO`.
- Initial schema (migration 1): collections, folders, images, tags, image_tags, image_metadata, color_palettes, app_settings with constraints, composite same-collection foreign keys and indexes.
- Repository layer for all initial entities: collections, nested folders (cycle prevention, safe reparent/move deletion), images (aspect ratio, content hash lookup, cascade), tags (Unicode-normalized uniqueness, many-to-many), metadata, palettes and settings.
- Local storage provider rooted at the Tauri app data directory with layout initialization, staged original import/commit (no overwrite), atomic derivative writes, safe deletion, temp cleanup, traversal/symlink protection.
- Database and storage initialize automatically when the app launches; data persists across restarts.
- Frontend remains the Phase 1 shell; image import, gallery, viewer and organization UI arrive in later phases.

**Phase 3 — Image Importing and Processing:** implemented.

- Local import pipeline with content-based format validation, BLAKE3 content hashing, duplicate detection and staging/atomic commit/cleanup.
- Supported inputs: JPEG, PNG, WebP and GIF (static first frame). AVIF is detected and rejected with a clear message because the decoder is not enabled in this build.
- EXIF extraction (Make/Model/Orientation and other fields as JSON) with EXIF orientation applied to display dimensions and derivatives; originals remain byte-for-byte untouched.
- Optimized lossy WebP derivatives: gallery thumbnail (max edge 512px) and viewer preview (max edge 2048px).
- Deterministic local palette extraction (up to 16 distinct colors, transparent pixels excluded, median-cut over 5-bit RGB buckets, dominant color at position 0) and tone classification (`dark`/`light`/`mixed`/`unknown`).
- Safety limits: 200 MiB per file, 80 MP max pixels, 30,000px max side, bounded memory allocation.
- Imports without an explicit collection go to an automatically managed `Unsorted` collection.
- Tauri commands: `import_images`, `regenerate_image_palette`, `regenerate_image_derivatives`; processing runs off the UI thread.
- Frontend: Import button in the toolbar and empty state, native multi-file picker via the Tauri dialog plugin, drag-and-drop overlay using Tauri window drag-drop events, and a per-file import report (imported / duplicate skipped / failed with reason).
- Gallery browsing, viewer and organization UI remain for later phases.

**Phase 4 — Main Library and Masonry Gallery:** implemented.

- Explorer sidebar: All images, Favorites, collections with image counts, expandable nested folder tree with subtree counts; create/rename/reorder (move up/down)/delete collections; create/rename/delete folders; context menus on collections and folders.
- Collection deletion is allowed only when empty (blocked with a clear message otherwise); folder deletion moves its images to the collection root and reparents child folders without deleting originals.
- Masonry gallery: genuine shortest-column masonry computed from stored image dimensions, responsive column count (min ~270px columns), preserved aspect ratios, retained scroll context, thumbnails only, native lazy image loading, pagination (60/page) with IntersectionObserver auto-load plus Load more fallback.
- Image cards: thumbnail with fallback, title/filename, resolution/dominant color metadata, tone badge when known, favorite toggle (indicator always visible when favorited), selection state, hover actions, right-click/More context menu with favorite and Move to….
- Move image dialog: choose destination collection and nested folder (or collection root); backend validates destination ownership.
- Custom local asset protocol `omamuse://localhost/<variant>/<image-id>` serving validated thumbnails, previews and originals from managed storage; CSP updated with `omamuse:`.
- Backend library service/commands for collection/folder summaries and CRUD, paged gallery queries (`all`, `favorites`, `collection`, recursive `folder` subtree), favorite toggling and image moves.
- Dialogs use theme tokens, Escape/scrim dismissal and focus handling; context menus are keyboard-dismissible.
- The image detail viewer, metadata inspector, palette UI, search/filter/sort UI and tag management remain for later phases.

**Phase 5 — Image Detail Viewer:** implemented.

- Clicking a gallery card opens a full-window integrated viewer (portal overlay; no separate window) with a large aspect-preserving preview, prev/next arrows (wrap around loaded results, auto-loads more near the end), `Escape` to close, `Left`/`Right` navigation and `Enter`/Open Full toggling an in-app full-resolution original view (`View Fit` returns to the preview).
- Closing the viewer restores focus to the originating card and preserves the gallery scroll/context; selection remains on the active image.
- Right-side metadata inspector (independently scrollable) shows title, description, filename, library-relative storage path, resolution, size, format, tone, dominant color swatch, visual theme, design scheme, collection, folder, favorite status, tags and the extracted color palette.
- Copyable values use click-to-copy with per-row confirmation; long paths/values truncate with full value in the title tooltip.
- Palette displays up to 16 swatches in an 8-column grid; hovering/focusing reveals the uppercase HEX value, clicking copies it and shows `Copied #RRGGBB` feedback.
- Edit metadata dialog updates title, description, visual theme, design scheme and tags (comma-separated; names are normalized, deduplicated case-insensitively, reused or created), persisted in SQLite while preserving automatic tone/dominant color/EXIF/palette.
- Favorite toggle from the viewer and inspector; unfavoriting inside the Favorites view closes the viewer and removes the card.
- Actions: Export (native save dialog + byte-identical copy), Open Full/View Fit, Edit, Delete (confirmation; managed original + thumbnail + preview + DB records removed; files are staged in `tmp/` first and restored if the DB delete fails).
- Backend commands: `get_image_details`, `update_image_details`, `delete_image`, `export_image`; capability `dialog:allow-save` added for export.
- Search/filter/sort UI and full tag management are implemented in Phase 6.

**Phase 6 — Tags, Search and Filtering:** implemented.

- **Tag management:** explorer Tags section lists all tags with image counts; create, rename and delete tags via its plus button and hover/right-click menus. Deleting a tag removes only associations; images/files are untouched. The metadata editor shows existing tags as toggleable suggestion chips alongside the comma-separated tag input; multiple tags can be added/removed per image and tags are reused across collections.
- **Search:** toolbar search matches title, filename, description and tag names with case-insensitive substring matching. Whitespace-separated terms are ANDed across fields/tags; LIKE wildcards (`%`, `_`, `\`) are escaped. Search combines with the current navigation scope and all active filters, and is debounced in the UI with `useDeferredValue`.
- **Filters:** compact horizontal filter bar with Resolution (≥ 4K / ≥ 1080p / ≥ 720p by longest edge), Format, Tone, Dominant color, Visual theme, Design scheme and Tag selects, populated from distinct database facets and refreshed after imports/mutations. Collection, folder and favorites filtering remain the explorer/navigation scope and combine with attribute filters. Multiple filters combine with AND.
- **Sorting:** Recently imported (default), Recently modified, Filename, Dimensions, File size.
- **UI feedback:** active filter count and Clear in the explorer footer; Clear filters in the filter bar; a dedicated "No matching images" empty state with Clear filters when search/filters yield no results.
- **Tag commands:** `list_tags` (with counts), `create_tag`, `rename_tag`, `delete_tag`, `get_filter_facets`; gallery query extended with `filters` and `sort` fields.

**Phase 7 — Polish, Testing and Performance:** implemented.

- **Performance:** migration 2 adds indexes for `images.updated_at`, `images.file_size`, `collections.sort_order` and `folders(collection_id, parent_id, sort_order)`; verified automatic v1→v2 migration with pre-upgrade backup and preserved data. Large-library integration test seeds 1,000 images with varied formats/metadata/tags and exercises pagination, search, filters, all sort modes (seed ~146ms, query suite ~34ms on this machine).
- **Theme compatibility:** verified with an isolated light Omarchy fixture (`catppuccin-latte` palette) without modifying Omarchy configuration; added contrast-aware `--muted` derivation so low-contrast muted palette colors are lifted toward the foreground until they reach ≥3:1 on both main and deep surfaces. Covered by unit tests.
- **Keyboard navigation:** viewer Escape/Left/Right/Enter; global `/` and `Ctrl+F` focus search; `Ctrl+O` opens image import; `Ctrl+,` opens settings; shortcuts are suppressed while the viewer or a dialog is open; context menus focus their first enabled item and support ArrowUp/ArrowDown/Home/End/Escape.
- **Polish:** filter bar wraps to multiple rows on narrow windows instead of hiding filters horizontally; viewer keeps an independent snapshot so metadata edits that change filtered membership refresh the gallery behind the open viewer without closing it; stable image-card callbacks preserve memoization; settings copy updated; import/settings tooltips mention shortcuts.
- **Frontend tests:** added Vitest (Node environment, `react-dom/server`) with 14 tests covering formatters, image URLs, filter bar rendering/options, import summary statuses/errors and theme token mapping/contrast/fallback.
- **Reliability tests:** real v1→v2 migration backup/index verification, startup cleanup of stale temp files, and large-library query correctness/bounded timing.

**Phase 8 — V1 Release:** complete.

- Version finalized as **1.0.0** across npm, Cargo and Tauri configuration; bundle identifier remains `dev.omamuse.app`.
- Production build verified: `OmaMuse_1.0.0_amd64.deb` (3.53 MiB, desktop entry validated) and `OmaMuse_1.0.0_amd64.AppImage` (101.59 MiB).
- Packaged launches verified with isolated app data: extracted `.deb` binary and AppImage (`--appimage-extract-and-run`) both open a window, create the managed data layout and initialize SQLite schema v2 with `integrity_check = ok`.
- Backup/restore verified from a copied app-data backup using the packaged AppImage; library, collections, tags and thumbnails restored intact.
- Installation, upgrade/migration backup, recovery and known-limitations documentation added in [`docs/INSTALL.md`](docs/INSTALL.md).
- Release tagged locally as `v1.0.0`.

**Post-v1 — Multi-Image Sets:** implemented.

- Schema v3 adds `image_sets`, `image_set_members` and `image_set_tags` with a non-destructive migration that preserves all existing single-image rows and creates a pre-upgrade backup.
- Multi-file import shows the selection count and optional set title, imports in selection order with the first image as default cover, and creates one set when at least two images import successfully. Single-file imports keep the existing single-image behavior.
- Gallery shows one card per set using the cover thumbnail plus a subtle stacked-image icon and count; single-image cards are unchanged. Set cards support favorite, Move to…, Rename set…, Manage set… and Delete set….
- Carousel viewer: one image at a time with arrows, Left/Right keys, `1 / N` position indicator, clickable thumbnail strip, horizontal wheel/touchpad scrolling and touch swipe; shared Set inspector info is separated from Current image info/palette.
- Set management: rename, edit shared metadata/tags, change cover, reorder images, add images from picker, remove individual image (kept as a standalone single entry), move, favorite, and delete the entire set with confirmation. Removing from a two-image set dissolves it and transfers shared metadata to the remaining image.
- Set deletion stages all managed files for safe restore on failure and removes set/member rows and files cleanly. Direct image-level delete/favorite/move/metadata edit on set members is refused with a clear conflict error.
- Search/filter/facet/tag counts support set shared metadata, set tags and member technical filters.
- Tests: new Rust integration suite `src-tauri/tests/image_sets.rs` plus frontend carousel/card/import-dialog tests; docs updated across `PRODUCT_SPEC`, `DESIGN_SYSTEM`, `TECHNICAL_ARCHITECTURE`, `DATA_MODEL`, `ROADMAP`, `README`.

## V1 Features (implemented)

- Pinterest-style masonry gallery with preserved aspect ratios.
- Image importing via file picker and drag and drop, with content-hash duplicate detection and an automatic `Unsorted` collection for imports without a chosen destination.
- Original image preservation, thumbnails and viewer previews in local managed storage.
- Collections (flat), nested folders, reusable tags, favorites, titles, descriptions, search, filtering and sorting.
- Multi-image sets: one gallery card per set, carousel viewer with keyboard/arrow/wheel/touch/thumbnail navigation, shared set metadata/tags/favorite, cover selection, ordering, add/remove images and safe set deletion.
- Integrated image detail viewer with previous/next navigation and an in-app full-resolution view.
- Right-side metadata inspector with editable user metadata and automatic local metadata extraction.
- Deterministic local color palette extraction (up to 16 representative colors, click-to-copy HEX).
- Dynamic Omarchy theme and configured system font integration.

See `docs/PRODUCT_SPEC.md` for complete requirements and V1 exclusions.

## Technology Stack

| Technology | Purpose |
|---|---|
| Tauri 2 | Native desktop framework |
| React 19 | Frontend interface |
| TypeScript | Type safety |
| Vite | Build tooling |
| Rust | Native backend |
| Tailwind CSS v4 + semantic CSS tokens | Styling following Omarchy themes |
| SQLite (`rusqlite`, bundled) | Local database |
| `image`, `kamadak-exif`, `blake3`, `webp` | Local decoding, EXIF, hashing, derivatives and palette extraction |

## Requirements

- Omarchy Linux (Wayland).
- Node.js `^20.19.0 || >=22.12.0` and npm.
- Rust 1.77.2+ (system toolchain or rustup).
- Tauri 2 Linux prerequisites: WebKitGTK 4.1, GTK 3, libsoup 3, librsvg (present on Omarchy).
- `libwebp` runtime/library for derivative encoding (present on Omarchy).
- JetBrains Mono family available as the fallback font (present on Omarchy as JetBrainsMono Nerd Font).

## Development

```bash
npm install
npm run dev            # Vite only at http://127.0.0.1:1420 (no native bridge)
npm run desktop        # Tauri window; starts Vite itself

npm test               # Vitest frontend tests
npm run typecheck      # strict TypeScript, no emit
npm run build          # typecheck + production frontend build
npm run desktop:build  # release binary + .deb + AppImage bundles
cd src-tauri && cargo test   # unit + integration tests (theme, database, storage, processing, library/asset protocol, large-library performance)
```

### Installation

For installation, upgrades, backup/recovery and release verification details, see [`docs/INSTALL.md`](docs/INSTALL.md). In short, on Omarchy run the v1.0.0 AppImage from `src-tauri/target/release/bundle/appimage/` (or build it with `npm run desktop:build`). Data lives under `~/.local/share/dev.omamuse.app/`; back up that directory while OmaMuse is closed.

In a plain browser (`npm run dev`) there is no Tauri bridge, so OmaMuse uses the bundled Tokyo Night fallback palette and font stack. Run `npm run desktop` to exercise the read-only Omarchy theme/font adapter.

### Omarchy Integration

OmaMuse always follows the active Omarchy theme and configured monospace font; there is no in-app theme override. The verified mechanism and token mapping are reused from Omaflix:

- Read `~/.local/state/omarchy/current/theme.name` and `theme/colors.toml`.
- Resolve colors through `omarchy-theme-color --file <colors.toml> --all` with a direct-parser fallback.
- Resolve the configured font via `fc-match monospace` (fontconfig, same as `omarchy font current`).
- Poll a cheap revision string every 2.5 s and refresh on focus/visibility.
- Fall back to bundled Tokyo Night only when Omarchy state is unavailable or the palette is unusable.

Details and limitations are recorded in `docs/theme.md` and `docs/environment.md`.

### Importing Images

Use **Import** in the toolbar or empty state to open a native multi-file picker, or drop image files onto the window. Imports without an explicit collection go to an automatically created **Unsorted** collection.

- Selecting one file imports it as a regular single image exactly as before.
- Selecting/dropping multiple files shows the selection count and an optional **Set title** prompt; on confirm, successfully imported images become one image set in selection order (first image = default cover). If fewer than two import successfully, the image remains a single entry.
- Accepted content: JPEG, PNG, WebP, GIF (static first frame). Unsupported or corrupt files fail individually without affecting the rest of the batch.
- Duplicate files are detected by BLAKE3 content hash and skipped by default; the report shows the existing image ID.
- A per-file report shows imported, duplicate-skipped and failed items with reasons, and notes when an image set was created.
- Thumbnails (max 512px) and previews (max 2048px) are generated as lossy WebP; originals are preserved untouched.
- Palette and tone are extracted locally and deterministically; regeneration commands exist for palette and derivatives.

### Image Sets

- Sets appear as one masonry card using the cover thumbnail with a subtle stacked-image icon and member count.
- Clicking a set opens the viewer carousel: one image at a time, overlay arrows, `1 / N` position, thumbnail strip, Left/Right keys, horizontal wheel/touchpad and touch swipe.
- The inspector separates shared **Set** metadata (title, description, collection, folder, theme, scheme, favorite, tags) from **Current image** facts and palette.
- Card context menu and viewer actions support: Rename set, Edit set metadata/tags, Manage set (change cover, reorder, add images, remove image, delete set), Move set, Favorite set, Remove current image from set (kept in library as a single entry), and Delete set with confirmation.
- Removing from a two-image set dissolves the set into a single-image entry that inherits the shared metadata; all files are preserved. Deleting a set removes all member files and database records safely with confirmation.

### Library Navigation

- The explorer lists **All images**, **Favorites** and collections with total image counts. Expanding a collection loads its folder tree; folder counts include all descendant folders.
- Selecting a collection shows all images in that collection (folders included); selecting a folder shows images in that folder and its subfolders.
- Collection/folder actions are available from the hover **⋯** button or right-click menu. Image actions (favorite, move) are available on cards via hover buttons or right-click.
- Images are served to the WebView only through the local `omamuse://` custom protocol, resolved by image ID and variant; no arbitrary filesystem paths are exposed.

## Project Structure

```text
omamuse/
├── AGENTS.md
├── README.md
├── index.html
├── package.json
├── tsconfig.json
├── vite.config.ts
├── docs/
│   ├── PRODUCT_SPEC.md
│   ├── DESIGN_SYSTEM.md
│   ├── TECHNICAL_ARCHITECTURE.md
│   ├── DATA_MODEL.md
│   ├── ROADMAP.md
│   ├── INSTALL.md
│   ├── environment.md
│   └── theme.md
├── references/
│   ├── 1-main.png
│   └── 2-openedImage.png
├── src/
│   ├── main.tsx
│   ├── app/                 shell and error boundary
│   ├── components/          reusable UI primitives, dialogs, context menu, icons
│   ├── features/import/     file picker/drag-drop hook, import set title dialog, report UI, types
│   ├── features/library/    explorer tree + tags, filter bar, masonry gallery/cards, viewer/carousel, set manager, inspector, dialogs, API/types
│   ├── features/settings/   Omarchy theme bridge, token mapping, hook
│   ├── lib/                 IPC bridge, image URL, clipboard, formatters, small utilities
│   └── styles/index.css     design tokens, fallback theme, shell, gallery, dialog styles
├── vitest.config.ts         frontend test configuration (tests live beside sources as *.test.ts / *.test.tsx)
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json
    ├── capabilities/default.json
    ├── src/
    │   ├── main.rs
    │   ├── lib.rs
    │   ├── error.rs         typed application errors
    │   ├── state.rs         app state: database + storage provider
    │   ├── omarchy.rs       read-only Omarchy theme/font adapter
    │   ├── models/          shared data models and import/result DTOs
    │   ├── database/
    │   │   ├── mod.rs       connection configuration and handle
    │   │   ├── migrations.rs
    │   │   ├── migrations/0001_initial_schema.sql, 0002_performance_indexes.sql, 0003_image_sets.sql
    │   │   ├── validation.rs
    │   │   └── repositories/  collections, folders, images, image_sets, tags, metadata, palettes, settings
    │   ├── storage/
    │   │   ├── mod.rs       StorageProvider trait, derivatives, staging
    │   │   └── local_storage.rs
    │   ├── services/        metadata/EXIF, thumbnail/preview, palette/tone, import/regeneration,
    │   │                    library queries/summaries, image sets, asset loading
    │   ├── commands/        Tauri commands for import, regeneration, collections, folders, gallery, images, sets
    │   └── protocol.rs      `omamuse://` local asset protocol handler
    └── tests/
        ├── fixtures/        small JPEG-with-EXIF and GIF test fixtures
        ├── image_sets.rs    multi-image import/order, gallery cards, management, dissolve/delete, migration tests
        ├── phase2.rs        database, migration, repository and storage integration tests
        ├── phase3.rs        import pipeline, EXIF, derivatives, palette, cleanup integration tests
        ├── phase4.rs        collection/folder summaries, gallery queries, move/favorite, asset loading tests
        ├── phase5.rs        image details, metadata/tag editing, safe delete, export tests
        ├── phase6.rs        search, filters, sorting, tag management, filter facets tests
        └── phase7.rs        migration upgrade/backup, startup cleanup, 1000-image performance tests
```

V1.0.0 release is prepared from the structure above following `docs/ROADMAP.md`.

### Local Library Data

The app stores its managed data under the Tauri application data directory (`~/.local/share/dev.omamuse.app/` on Omarchy):

```text
database/omamuse.db   SQLite database and migrations
library/images/       preserved original images (storage keys: images/<uuid>.<ext>)
thumbnails/           gallery thumbnails (uuid.webp)
previews/             viewer previews (uuid.webp)
cache/                regenerable cache
tmp/                  import staging / temporary files (cleaned at startup)
```

The database stores relative storage keys, never absolute filesystem paths.

**Backup and recovery:** quit OmaMuse and copy the whole `~/.local/share/dev.omamuse.app/` directory (database + `library/images/`, plus `thumbnails/` and `previews/` for a complete restore). Restore by copying it back while the app is closed. Automatic pre-migration database backups are written into `database/` as `omamuse.backup-v<from>-<timestamp>.db`. See [`docs/INSTALL.md`](docs/INSTALL.md) for exact commands and recovery details.

## Documentation

The project documentation is the source of truth for development.

| Document | Description |
|---|---|
| [AGENTS.md](AGENTS.md) | Coding agent instructions |
| [PRODUCT_SPEC.md](docs/PRODUCT_SPEC.md) | Product scope, requirements and V1 decisions |
| [DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) | Omarchy design and visual guidelines |
| [TECHNICAL_ARCHITECTURE.md](docs/TECHNICAL_ARCHITECTURE.md) | Application architecture |
| [DATA_MODEL.md](docs/DATA_MODEL.md) | SQLite schema and relationships |
| [ROADMAP.md](docs/ROADMAP.md) | Development phases and milestones |
| [INSTALL.md](docs/INSTALL.md) | Installation, upgrades, backup/recovery, verification and V1 limitations |
| [environment.md](docs/environment.md) | Verified development environment findings |
| [theme.md](docs/theme.md) | Verified Omarchy theme/font mechanism and limits |

## Known Limitations (V1.0.0 + Multi-Image Sets)

- Search uses SQLite `LIKE` substring matching (no FTS5 ranking yet).
- Supported inputs: JPEG, PNG, WebP and GIF (static first frame); AVIF is rejected. No video.
- Full-resolution viewing loads the managed original through the local protocol; very large originals may be memory-heavy. No zoom/pan.
- Collections are flat and non-empty collections must be emptied before deletion; folder reordering is not implemented (collection Move up/down is).
- Image sets require at least two images; importing multiple files where fewer than two import successfully leaves the imported image as a regular single entry. A set reduces to a single-image entry when one of its last two images is removed. Set member files still count individually in collection/folder explorer counts; the gallery shows one card per set.
- Thumbnails/previews are not auto-regenerated in bulk if missing; keep them in backups or use the regeneration command.
- No auto-update, code signing, arm64 build or AppImage desktop-menu integration.
- Secondary GUI actions (native file picker/drag-drop, export save dialog, click-to-copy, metadata edit submit, delete confirmation) are covered by backend tests and build checks; primary gallery/viewer/search/filter/tag flows, image sets, and theme switching were verified in the live window.
- See [`docs/INSTALL.md`](docs/INSTALL.md) for the complete list.

## License

This project is licensed under the [MIT License](LICENSE).

---

**OmaMuse — Your visual inspiration, organized.**
