# OmaMuse — Product Specification

## 1. Overview

OmaMuse is an Omarchy-exclusive, local-first desktop application for collecting, organizing and managing visual inspiration.

It provides a Pinterest-style masonry library, collections and nested folders, reusable tags, search and filtering, an integrated image detail viewer with a technical metadata inspector, and automatic local color palette extraction.

OmaMuse is designed to feel like a native member of the Omarchy desktop ecosystem. It uses the active Omarchy theme and the configured Omarchy system font, and works entirely offline.

## 2. Product Goals

- Keep all images and structured data on the user's machine.
- Preserve original image files and never silently destroy user data.
- Make large local visual libraries pleasant to browse with an image-first interface.
- Provide lightweight organization (collections, folders, tags, favorites) without database-like complexity in the UI.
- Integrate with the active Omarchy theme and typography automatically.
- Remain a focused, maintainable desktop application rather than a generic web app.

## 3. Target User and Environment

- Primary user: Omarchy Linux desktop users who collect visual references (UI, web, interior, architecture, photography, typography, color palettes, and similar material).
- Environment: Omarchy Linux (Arch-based, Wayland), single local user.
- Window: desktop-first, resizable, usable from a compact laptop window to a large display.
- No touch or mobile-first layout is required.

## 4. Core Concepts

### Image

An imported visual asset stored as an original file in the application-managed local library. Each image has a stable UUID, a captured original filename, stored metadata, a favorite flag, zero or more tags, one extracted tone/dominant color, and one extracted color palette.

### Collection

The primary organizational container for images. Collections are flat in V1: an image belongs to exactly one collection. Collections can contain folders and images.

### Folder

An optional hierarchical container inside a single collection. Folders can nest arbitrarily within the same collection. An image with no folder belongs directly to its collection.

### Tag

A reusable, collection-independent label. Tags have a stable UUID and a case-insensitive unique name. Many images can share a tag and one image can have multiple tags.

### Favorite

An image property, not a separate collection. Favorites can be viewed as a filtered library view.

### Palette and Visual Metadata

Each image stores automatically extracted local metadata:

- Width, height, aspect ratio, file size, format, MIME type, original filename.
- Available EXIF metadata.
- Tone: `dark`, `light`, `mixed` or `unknown`.
- A deterministic palette of up to 16 representative colors (targeting 16 when the image has enough distinct colors).
- Dominant color: palette position 0.

User-defined metadata:

- Title.
- Description.
- Tags.
- Visual theme.
- Design scheme.

### Theme and Typography

- OmaMuse always follows the active Omarchy theme. There is no separate in-app light/dark mode or theme picker in V1.
- If Omarchy's theme cannot be read, a bundled Tokyo Night fallback is used so the app is never unstyled or unreadable.
- Typography uses the configured Omarchy monospace font, resolved via fontconfig, with JetBrainsMono Nerd Font / JetBrains Mono as fallback. No fonts are bundled.

## 5. V1 Functional Requirements

### 5.1 Image Import

- Import via file picker and drag and drop.
- Support selecting multiple files at once.
- Supported formats: JPEG/JPG, PNG, WebP and GIF (static first-frame preview). AVIF is recognised but not supported by the current build and is rejected with a clear message.
- Validate files by content (magic bytes / successful decode), not only by extension.
- Imports that do not specify a destination collection go to an automatically managed `Unsorted` collection (created on demand).
- Copy imported originals into application-managed storage; never move or modify source files.
- Preserve original bytes and quality. Derivatives (thumbnails and previews) are generated separately.
- Detect duplicates by content hash. By default, skip duplicates and report them to the user with a reference to the existing image; the user may choose to allow duplicates only if a future explicit option is added.
- Handle corrupted, unsupported, oversized, or unreadable files gracefully with per-file errors and no partial database records or orphaned files.
- Apply EXIF orientation to displayed dimensions and derivatives while keeping the original file untouched.
- Bounded background processing so importing many images does not freeze the UI.

### 5.2 Storage and Derivatives

- Application-managed library root under the Tauri application data directory (`~/.local/share/dev.omamuse.app/` by convention).
- Store database, originals, thumbnails and previews separately.
- Database stores relative storage keys only; never absolute paths.
- Gallery uses optimized thumbnails; the viewer uses preview derivatives; full-resolution loading happens only when the user requests the full image.
- Missing derivatives can be regenerated locally from the original without modifying the original.
- Database and filesystem operations must use staging/cleanup so interrupted operations do not leave inconsistent state.

### 5.3 Collections and Folders

- Create, rename, delete and reorder collections.
- Display collections and nested folders in the explorer sidebar with image counts.
  - A collection's count is the total number of images in that collection (including all folders).
  - A folder's count includes images in that folder and all descendant folders.
  - Selecting a collection shows all images in it; selecting a folder shows images in that folder and its subfolders.
- Create, rename and delete nested folders inside a collection.
- Move images between collections and folders (via image actions/context menu).
- Expand/collapse folder trees; clear selection states; contextual actions.
- Collection/folder deletion must never silently delete original image files.
  - Current V1 behavior: deleting a non-empty collection is refused with a clear explanation; empty collections can be deleted. Deleting a folder moves its images to the collection root and reparents child folders to the deleted folder's parent.

### 5.4 Tags

- Create, rename and delete reusable tags from the explorer Tags section, with per-tag image counts.
- Add and remove multiple tags on an image (comma-separated input plus toggleable existing-tag suggestions in the metadata editor).
- Tag names are unique case-insensitively using Unicode-safe normalization; renaming keeps the tag ID.
- Deleting a tag removes only its image associations; images and files are untouched.
- Selecting a tag in the explorer (or Tag filter) filters the current view; selecting it again clears the tag filter.

### 5.5 Browsing and Gallery

- Genuine Pinterest-style masonry layout preserving original aspect ratios.
- Responsive column count based on available width.
- Thumbnail-based rendering, lazy loading, smooth scrolling.
- Image cards with subtle borders, theme-aware hover/focus/selection, favorite indicator, title and compact metadata.
- Empty, loading and error states.
- Search, filtering and sorting controls accessible without dominating the gallery.
- No loading of the entire image library into React memory for filtering or sorting.

### 5.6 Image Detail Viewer

- Opens inside the main application window, not in a separate window.
- Large centered image preview scaled to fit while preserving aspect ratio.
- Previous/next navigation across the current result context.
- Keyboard: `Escape` closes, `Left`/`Right` navigate, `Enter` opens/toggles the full-resolution view.
- `Open Full` opens the in-app full-resolution view; V1 does not launch external image-viewer applications.
- Right-side metadata inspector showing file information, visual metadata, organization (tags, collection, favorite), copyable values, and independently scrollable content. The local storage path is shown as the library-relative storage key (for example `images/<uuid>.png`) rather than exposing absolute home-directory paths.
- Editable user metadata: title, description, tags, visual theme, design scheme. Tags are edited as a comma-separated list; names are trimmed, normalized and deduplicated case-insensitively, reusing existing tags or creating new ones.
- Color palette: up to 16 clickable swatches, HEX value on hover, click copies HEX, visible copy feedback.
- Viewer actions: Export/Download (save a copy via a destination dialog), Open Full, Edit metadata, Delete (with confirmation, visually distinguished as destructive).
- Closing the viewer restores the previous browsing context and focus.

### 5.7 Search, Filtering and Sorting

- Search: title, filename, description, tags using case-insensitive substring matching. Whitespace-separated terms are ANDed; LIKE wildcards are escaped; search is debounced in the UI.
- Filters: collection, folder and favorites (via navigation scope) plus Resolution (minimum longest edge presets ≥4K / ≥1080p / ≥720p), image format, tone, dominant color, visual theme, design scheme and tag. Filters combine with AND and with search.
- Sorting: recently imported (default), recently modified, filename, dimensions, file size.
- Active filter count and clear controls are shown in the explorer footer and filter bar; an empty filtered result shows a "No matching images" state with Clear filters.
- Multiple filters combine predictably; filtering and sorting are performed in SQLite; responsive on large libraries. Search currently uses parameterized LIKE queries with escaped wildcards (SQLite FTS5 is a future option if scale requires it).

### 5.8 Favorites

- Toggle favorite from gallery and viewer.
- Favorite state persists in SQLite.

### 5.9 Settings

Minimal V1 settings, stored in SQLite:

- Last selected collection and folder.
- Explorer sidebar width.
- Gallery sort order and column preference where applicable.
- Thumbnail/preview preferences where applicable.
- Appearance information is read-only: active Omarchy theme slug/mode and resolved font. Theme selection is not stored or overridden by OmaMuse.

### 5.10 Omarchy Integration

- Read-only integration with `~/.local/state/omarchy/current` (theme name, resolved palette) through Omarchy's resolver.
- Live theme updates without restart via cheap revision polling plus focus/visibility refresh.
- Font resolved from fontconfig (`fc-match monospace` / Omarchy's current monospace font).
- No writes to Omarchy configuration; no elevated privileges.
- Reuse Omaflix's existing theme adapter, token mapping and polling design rather than creating a competing theme system.

## 6. Key User Flows

### Import Images

Select or drop images -> validate -> copy to managed storage -> extract metadata, tone and palette -> generate thumbnail and preview -> save database records -> images appear in the library. Failures produce clear per-file feedback without corrupting the library.

### Organize

Create collections and nested folders in the explorer -> select a destination -> move images between collections/folders -> add, create or remove tags from the inspector or context actions -> favorite images.

### Browse and Inspect

Browse masonry gallery in a selected collection/folder/favorites/search result -> click a card -> viewer opens with image preview and right inspector -> navigate with arrows or on-screen controls -> edit metadata/tags -> copy palette colors -> export or open full resolution -> close and return to the previous position.

### Delete

Delete an image only after explicit confirmation; remove its managed original, derivatives and database row safely. Delete collections/folders/tags according to the safe organizational deletion rules below.

### Theme Change

Change the active Omarchy theme from the desktop -> OmaMuse updates colors within one poll interval or immediately when focused, without restart. If Omarchy's theme state becomes unreadable, OmaMuse falls back to Tokyo Night.

## 7. Deletion and Safety Rules

| Action | Required behavior |
|---|---|
| Delete tag | Remove image-tag links; images stay untouched |
| Delete folder | Explicit action. Images in the folder move to the collection root (or to an explicitly chosen destination). Child folders must be reparented or explicitly chosen for deletion. Never delete original images. |
| Delete collection | If non-empty, refuse unless the user explicitly chooses a destination collection to move images/folders into (or empties it first). Never delete original images. |
| Delete image | Explicit confirmation. Remove managed original, thumbnails/previews and database records using a safe staging/cleanup sequence. Never touch files outside the managed library. |
| Delete folder/collection containing favorites | Same rules; favorite is only an image property. |

Additional safety requirements:

- Never overwrite originals during import or derivative generation.
- Never execute shell commands from imported filenames or metadata.
- Prevent path traversal and validate all storage keys.
- Keep destructive actions visually distinct and confirmed.
- Preserve data across app updates via versioned SQLite migrations and backup-before-migration.

## 8. Non-Functional Requirements

### Local-first and privacy

- No accounts, servers, telemetry, remote APIs, cloud sync, or external image hosting in V1.
- No network access is required for any V1 feature.

### Performance

- Gallery rendering uses thumbnails and lazy loading.
- Image processing runs off the UI thread with bounded concurrency.
- SQLite queries use indexes and pagination; search stays responsive with larger libraries.
- Avoid loading full-resolution originals in gallery or by default in the viewer.

### Reliability

- Versioned migrations, foreign-key enforcement, transactions for multi-step operations.
- Safe handling of interrupted imports/deletes, corrupted images, missing files and database failures.
- Application restart preserves library and organization data.

### Accessibility and usability

- Keyboard-accessible controls with visible focus.
- Tooltips for icon-only actions.
- Predictable shortcuts; avoid conflicts with Omarchy desktop shortcuts.
- Clear error and success feedback; confirm destructive actions.
- Respect reduced-motion preferences.

### Omarchy design

- Follow `docs/DESIGN_SYSTEM.md` and the active Omarchy theme/font.
- Keep interface compact, image-first and consistent with Omarchy conventions.

## 9. Explicitly Excluded From V1

- Cloud synchronization, self-hosted/VPS sync, remote storage, cloud backups.
- User accounts or authentication.
- AI-powered classification or image descriptions.
- External APIs or third-party network services.
- Cross-platform Windows/macOS support.
- In-app theme selection or independent light/dark mode.
- Launching external image-viewer programs for Open Full.
- Multiple collections per image; collection nesting.
- Advanced smart collections/color search beyond the specified V1 filters.

## 10. Resolved V1 Product Decisions

1. Collections are flat; folders provide hierarchy inside collections.
2. OmaMuse always follows the active Omarchy theme; Tokyo Night is only an automatic fallback when Omarchy cannot be read. No in-app theme picker.
3. `Open Full` / `Enter` opens an in-app full-resolution view; no external program launch in V1. Export uses a save dialog.
4. Duplicate imports are detected by content hash and skipped by default with a clear report.
5. Thumbnails and viewer previews are generated derivatives in V1.
6. The extracted palette contains up to 16 representative colors (16 when sufficient distinct colors exist); dominant color is palette position 0.
7. Tone values are `dark`, `light`, `mixed`, `unknown`.
8. The palette, image processing and metadata extraction run locally and deterministically.
9. Imports without an explicit collection are placed in an automatically managed `Unsorted` collection; AVIF is currently rejected as unsupported.
10. Reference screenshot extras: the status bar is included; `/` and `Ctrl+F` focus search; the reference theme-toggle icon is not implemented because theme follows Omarchy; sidebar filter controls and card badges appear only when backed by real data/filtering.

## 11. V1 Acceptance Summary

OmaMuse V1 is complete when, entirely offline on Omarchy:

- The application launches as a native-feeling Omarchy desktop window and follows the active Omarchy theme and configured font dynamically.
- Images can be imported locally by picker and drag/drop, validated, stored safely and deduplicated by content hash.
- Collections, nested folders, tags and favorites are fully manageable and persistent in SQLite.
- The gallery is a responsive, aspect-ratio-preserving masonry view using thumbnails.
- The integrated viewer provides preview/full-resolution viewing, keyboard navigation, metadata inspection/editing, palette copying, export and safe deletion.
- Search, multi-filter and sorting operate on SQLite without loading the entire library into frontend memory.
- Database migrations, foreign keys, transactions and safe filesystem cleanup protect user data.
- Automated checks pass and core workflows are manually verified on Omarchy/Wayland.
