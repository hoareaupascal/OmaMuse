# OmaMuse — Development Roadmap

## 1. Project Objective

OmaMuse is a local-first, Omarchy-exclusive desktop application for collecting, organizing and managing visual inspiration.

The objective is to build a lightweight, polished and reliable application that feels like a native member of the Omarchy ecosystem.

Development will be divided into incremental phases.

Each phase must produce a functional and testable result before proceeding to the next.

### Development Principles

- Build incrementally.
- Prioritize functionality over premature optimization.
- Maintain a working application throughout development.
- Reuse Omaflix infrastructure wherever appropriate.
- Follow the existing Omarchy design language.
- Avoid unnecessary dependencies.
- Test important functionality before marking tasks complete.
- Update project documentation when decisions change.

---

# PHASE 0 — Project Discovery and Preparation

## Objective

Understand the existing Omarchy environment, Omaflix implementation and project requirements before writing application code.

## Tasks

### 0.1 Project Documentation

- Read `PRODUCT_SPEC.md`.
- Read `DESIGN_SYSTEM.md`.
- Read `TECHNICAL_ARCHITECTURE.md`.
- Read `DATA_MODEL.md`.
- Read this roadmap.
- Read the project-level `AGENTS.md` when available.

### 0.2 Reference Inspection

Inspect both screenshots:

- `references/1-main`
- `references/2-openedImage`

Understand the intended layout, interactions and visual hierarchy.

### 0.3 Omaflix Inspection

Inspect the existing Omaflix codebase.

Identify:

- Tauri configuration.
- React and Vite setup.
- TypeScript conventions.
- Omarchy theme implementation.
- CSS variables and color handling.
- Theme-switching mechanism.
- Existing reusable components.
- Existing native integration patterns.

Document what can be reused.

### 0.4 Omarchy Environment Inspection

Inspect the current Omarchy environment.

Identify:

- System font configuration.
- JetBrains Mono availability.
- Relevant desktop conventions.
- Theme configuration.
- Available native integration opportunities.

### Acceptance Criteria

- Existing Omaflix infrastructure has been inspected.
- Theme implementation and reuse strategy are documented.
- Project architecture has been reviewed.
- Dependencies and implementation choices are justified.
- No application implementation has started prematurely.

---

# PHASE 1 — Project Foundation

## Objective

Establish the application foundation and ensure OmaMuse launches successfully on Omarchy.

## Tasks

### 1.1 Application Initialization

Set up:

- Tauri.
- React.
- TypeScript.
- Vite.
- Rust backend.
- Tailwind CSS, if compatible with the existing Omaflix styling architecture.

Reuse Omaflix configuration and infrastructure where appropriate.

### 1.2 Application Structure

Establish the initial frontend and Rust directory structure.

Follow the architecture defined in `TECHNICAL_ARCHITECTURE.md`.

### 1.3 Omarchy Theme Integration

This is a critical milestone.

- Reuse the existing Omaflix theme implementation (Rust adapter, token mapping, polling hook, bridge).
- Integrate the current Omarchy theme; always follow the active Omarchy theme and automatically fall back to Tokyo Night only when it cannot be read.
- Support dynamic theme changes without restart.
- Resolve the configured Omarchy monospace font via fontconfig and use it as the primary font.
- Use the JetBrainsMono Nerd Font / JetBrains Mono family stack as fallback.
- Verify theme consistency across application components.

Do not create a duplicate theme system or an in-app theme override.

### 1.4 Initial Application Shell

Create:

- Main application window.
- Navigation rail.
- Explorer sidebar.
- Main content area.
- Top toolbar.
- Basic settings access.

At this stage, placeholder content is acceptable.

### Acceptance Criteria

- OmaMuse launches successfully on Omarchy.
- Application shell is functional.
- Theme integration works.
- Typography follows the specified font priority.
- Window resizing works.
- No unnecessary backend or cloud infrastructure exists.

---

# PHASE 2 — Database and Local Storage Foundation

## Objective

Implement the local database and application-managed image storage.

## Tasks

### 2.1 SQLite Integration

Implement SQLite connectivity.

Create the initial migration system.

Implement the tables defined in `DATA_MODEL.md`:

- Images.
- Collections.
- Folders.
- Tags.
- Image tags.
- Image metadata.
- Color palettes.
- Application settings.

### 2.2 Filesystem Storage

Implement the local storage provider.

Responsibilities:

- Application data directory initialization.
- Library directory management.
- Image storage.
- Thumbnail storage.
- Cache management.
- Relative storage references.

### 2.3 Repository Layer

Implement database repositories for:

- Images.
- Collections.
- Folders.
- Tags.
- Metadata.
- Color palettes.
- Settings.

### 2.4 Storage Reliability

Implement:

- Transaction handling.
- Foreign key enforcement.
- Safe filesystem operations.
- Error handling.
- Database migration tests.

### Acceptance Criteria

- Database initializes correctly.
- Migrations work.
- All initial entities can be created and retrieved.
- Files can be stored locally.
- Data persists after restarting the application.
- Filesystem and database operations handle failures safely.

---

# PHASE 3 — Image Importing and Processing

## Objective

Implement the complete local image importing pipeline.

## Tasks

### 3.1 Image Importing

Support:

- File picker importing.
- Drag-and-drop importing.
- Multiple image selection.
- Duplicate detection by content hash; skip duplicates by default and report the existing image ID.

Validate imported files by content before processing, handle corrupted/unsupported/oversized files gracefully, and use staging/cleanup so failed imports leave no partial records or orphan files.

### 3.2 Image Storage

- Copy original images into the managed library.
- Generate stable image IDs.
- Preserve original image quality.
- Store relative storage references.

### 3.3 Metadata Extraction

Automatically extract:

- Filename.
- File format.
- MIME type.
- File size.
- Width.
- Height.
- Aspect ratio.
- Available EXIF metadata.

### 3.4 Thumbnail and Preview Generation

Generate optimized thumbnails for gallery rendering and viewer previews.

Requirements:

- Preserve aspect ratios (EXIF orientation applied).
- Avoid modifying originals.
- Store thumbnails and viewer previews separately.
- Avoid unnecessary regeneration; regenerate missing derivatives on demand.

### 3.5 Color Palette Extraction

Implement local deterministic color extraction.

- Extract up to 16 representative distinct colors (16 when sufficient distinct colors exist), with position 0 as the dominant color.
- Exclude fully transparent pixels and downsample before extraction.
- Save palette information in SQLite.
- Support regeneration.

### Acceptance Criteria

- Images can be imported successfully.
- Multiple files can be imported.
- Original images are preserved.
- Metadata is extracted correctly.
- Thumbnails are generated.
- Color palettes are stored.
- Invalid and corrupted files are handled gracefully.
- Import failures do not leave inconsistent database records.

---

# PHASE 4 — Main Library and Masonry Gallery

## Objective

Implement the primary OmaMuse browsing experience.

Visual reference: `references/1-main`

## Tasks

### 4.1 Collection Management

Implement:

- Create collections.
- Rename collections.
- Delete collections.
- Collection navigation.
- Collection image counts.
- Collection ordering.

### 4.2 Folder Management

Implement:

- Create folders.
- Rename folders.
- Delete folders.
- Nested folder structures.
- Expandable and collapsible folder tree.
- Move images between folders.

### 4.3 Gallery

Implement the Pinterest-style masonry layout.

Requirements:

- Preserve original aspect ratios.
- Responsive column count.
- Consistent spacing.
- Thumbnail-based rendering.
- Lazy loading.
- Smooth scrolling.
- Efficient rendering with large libraries.

### 4.4 Image Cards

Implement:

- Image preview.
- Image title.
- Favorite indicator.
- Selection states.
- Hover actions.
- Context menu.

### 4.5 Navigation

Connect the explorer sidebar to the main gallery.

Selecting a collection or folder must display the corresponding images.

### Acceptance Criteria

- Collections and folders are fully manageable.
- Images appear in the correct locations.
- Masonry layout works correctly.
- Images retain their original aspect ratios.
- Gallery scrolling remains responsive.
- Empty states are handled correctly.

---

# PHASE 5 — Image Detail Viewer

## Objective

Implement the dedicated image inspection experience.

Visual reference: `references/2-openedImage`

This is one of the most important parts of OmaMuse.

## Tasks

### 5.1 Integrated Image Viewer

Clicking an image opens the viewer inside the main application window.

Implement:

- Large centered image preview.
- Aspect-ratio preservation.
- Theme-aware background.
- Previous and next navigation.
- Escape to close.
- Left and right arrow navigation.
- Enter / Open Full toggles an in-app full-resolution view (no external program launch in V1).

### 5.2 Metadata Inspector

Implement the persistent right-side panel.

Display:

- Filename.
- Title.
- Description.
- Local storage path.
- Resolution.
- File size.
- Format.
- Tone.
- Dominant color.
- Visual theme.
- Design scheme.
- Associated collection.
- Tags.
- Favorite status.

### 5.3 Metadata Editing

Allow editing:

- Image title.
- Description.
- Tags.
- Visual theme.
- Design scheme.

Persist modifications in SQLite.

### 5.4 Color Palette

Implement the up-to-16-color palette (16 when sufficient distinct colors exist).

- Display representative colors.
- Show HEX values on hover.
- Copy HEX values on click.
- Provide copy feedback.

### 5.5 Viewer Actions

Implement:

- Export image (save a copy via destination dialog).
- Open Full (in-app full-resolution view).
- Edit metadata.
- Delete image with confirmation and safe cleanup.

### Acceptance Criteria

- Viewer opens correctly from the gallery.
- Image navigation works.
- Metadata is displayed correctly.
- Metadata modifications persist.
- Color palette works.
- Viewer remains responsive.
- Closing the viewer returns to the previous browsing context.

---

# PHASE 6 — Tags, Search and Filtering

## Objective

Make the library efficient to organize and navigate as it grows.

## Tasks

### 6.1 Tag Management

Implement:

- Create tags.
- Rename tags.
- Delete tags.
- Add multiple tags to an image.
- Remove tags from an image.
- Reuse tags across collections.
- Display associated tags in the inspector.

### 6.2 Search

Implement local search against SQLite.

Support:

- Image title.
- Filename.
- Description.
- Tags.

Consider FTS5 if appropriate.

### 6.3 Filters

Implement filtering by:

- Collection.
- Folder.
- Favorites.
- Image format.
- Resolution.
- Tone.
- Dominant color.
- Visual theme.
- Design scheme.

### 6.4 Sorting

Support useful sorting options:

- Recently imported.
- Recently modified.
- Filename.
- Image dimensions.
- File size.

### Acceptance Criteria

- Search returns accurate results.
- Tags can be managed independently.
- Multiple filters can be combined.
- Sorting works correctly.
- Filtering does not require loading the entire library into React.
- Search and filtering remain responsive with larger libraries.

---

# PHASE 7 — Polish, Testing and Performance

## Objective

Bring OmaMuse to a stable, polished and reliable first release.

## Tasks

### 7.1 Interface Polish

Review:

- Spacing.
- Typography.
- Icons.
- Borders.
- Hover states.
- Focus states.
- Dialogs.
- Tooltips.
- Empty states.
- Error messages.

Verify compatibility with Omarchy themes.

### 7.2 Keyboard Navigation

Implement and verify useful shortcuts.

Examples:

| Shortcut | Action |
|---|---|
| Escape | Close viewer or dialog |
| Left Arrow | Previous image |
| Right Arrow | Next image |
| Ctrl + F | Focus search |
| Ctrl + O | Import images |
| Ctrl + , | Open settings |

Avoid conflicting with existing Omarchy desktop shortcuts.

### 7.3 Performance

Test with increasingly large image libraries.

Verify:

- Thumbnail loading.
- Lazy loading.
- Memory usage.
- Gallery scrolling.
- Search performance.
- Database query efficiency.
- Image viewer responsiveness.

### 7.4 Reliability

Test:

- Application restarts.
- Interrupted imports.
- Missing files.
- Corrupted images.
- Database failures.
- File deletion.
- Database migrations.

### 7.5 Automated Testing

Implement relevant Rust, frontend and integration tests.

### Acceptance Criteria

- Main application workflows work reliably.
- No critical errors remain.
- Database integrity is maintained.
- Performance is acceptable with large libraries.
- Theme compatibility has been verified.
- Automated tests pass.
- Application is ready for local daily use.

---

# PHASE 8 — V1 Release

## Status

Completed for **v1.0.0**: production bundles built and launch-verified, backup/restore verified, installation and recovery documented in `docs/INSTALL.md`, release tagged `v1.0.0`.

## Objective

Prepare OmaMuse for regular use on Omarchy.

## Tasks

- Finalize application configuration.
- Verify production builds.
- Verify application data directories.
- Verify installation and launch.
- Document installation.
- Document backup and recovery.
- Update README.
- Review known limitations.
- Tag the first stable release.

### V1 Release Requirements

OmaMuse V1 must provide:

- Fully local operation.
- Omarchy theme integration.
- Local image importing.
- Managed image storage.
- SQLite persistence.
- Collections and nested folders.
- Tags.
- Pinterest-style masonry gallery.
- Image detail viewer.
- Right-side metadata inspector.
- Automatic metadata extraction.
- Color palette extraction.
- Favorites.
- Search.
- Filtering.
- Sorting.
- Reliable local data management.

No cloud account or remote service should be required.

---

# POST-V1 — MULTI-IMAGE SETS

## Status

Implemented as an additive post-v1 feature on schema v3.

## Objective

Group multiple imported images into one Pinterest-style gallery card and browsable carousel while preserving existing single-image behavior and local-first storage.

## Tasks

- Add schema v3 (`image_sets`, `image_set_members`, `image_set_tags`) with an additive, non-destructive migration that preserves existing single-image rows.
- Group successful multi-file imports into one ordered set with optional title and first image as cover; keep single-file import behavior unchanged.
- Render one masonry card per set using cover thumbnail with subtle stacked-image icon and count.
- Add carousel viewer with arrows, Left/Right keys, position indicator, thumbnail strip, horizontal wheel/touchpad and touch navigation.
- Separate shared set metadata/tags/favorite/collection/folder from per-image technical metadata in inspector.
- Add set management: rename, shared metadata/tags edit, cover change, reorder, add images, remove individual image (kept as single), move, favorite, delete set with confirmation.
- Handle two-image set reduction gracefully (dissolve to single image inheriting shared metadata); safe staged deletion of all set files/rows; guards for direct member operations.
- Extend gallery search/filters/facets/tag counts for sets; update docs and tests.

## Acceptance Criteria

- Existing single-image records, imports, cards and viewer remain unchanged after migration.
- Multiple images can be imported as one set, browsed in order, and fully managed with no orphan files/rows or broken references.
- Rust and frontend test suites cover import grouping, ordering, one-card-per-set gallery, carousel navigation, management operations, cleanup and migration preservation.

---

# FUTURE — POST-V1

These features are explicitly excluded from the initial release.

Potential future developments:

## Cloud Storage

- Self-hosted VPS storage.
- S3-compatible storage.
- Remote image access.
- Optional cloud backups.

## Synchronization

- Multi-device synchronization.
- Synchronization queues.
- Conflict resolution.
- Offline synchronization.
- Device management.

## Advanced Organization

- Smart collections.
- Advanced color search.
- More advanced visual classification.
- Additional metadata extraction.

*(Multi-image sets are implemented as a post-v1 feature above; they are no longer future work.)*

## Future Architectural Rule

Future functionality must build upon the existing local-first architecture rather than compromising the simplicity and reliability of V1.

---

# Development Workflow

## General Rules

1. Follow the phases in order.
2. Do not skip architectural preparation.
3. Do not implement multiple large phases simultaneously.
4. Keep the application functional after each phase.
5. Test completed functionality before proceeding.
6. Reuse Omaflix infrastructure whenever appropriate.
7. Update documentation when decisions change.
8. Avoid unnecessary dependencies.
9. Do not implement future cloud functionality during V1.
10. Report completed work, test results and outstanding issues.

## Agent Responsibilities

The `omarchy-dev` agent is responsible for:

- Omarchy-specific development conventions.
- Native-looking application implementation.
- Omarchy theme integration.
- Consistent visual design.
- Omarchy plugin development when required.

Other engineering tasks should follow the project's documented architecture and can be delegated to specialized agents when appropriate.

## Milestone Completion

A phase is considered complete only when:

- Its acceptance criteria are satisfied.
- Relevant tests pass.
- No critical regressions remain.
- Documentation is updated.
- The implementation is reviewed.

**The goal is not simply to generate the application quickly. The goal is to build a reliable, maintainable and genuinely native-feeling Omarchy application.**
