# OmaMuse — Design System

## 1. Design Philosophy

OmaMuse is an Omarchy-exclusive desktop application.

It must feel like a native member of the Omarchy ecosystem, not a generic web application packaged inside a desktop window.

The design philosophy is based on:

- Minimalism and functional clarity.
- Omarchy's visual identity and aesthetics.
- Information density without visual clutter.
- Consistent typography and spacing.
- Subtle interactions and transitions.
- Dark, terminal-inspired interfaces.
- Image-first presentation.

The interface should prioritize visual content while keeping navigation and metadata easily accessible.

**Core principle:** Follow Omarchy's existing design language rather than introducing an independent visual identity.

---

## 2. Omarchy Theme Integration

### 2.1 Existing Implementation Reuse

OmaMuse must reuse the existing Omarchy theme implementation from the Omaflix project wherever technically appropriate.

Before implementing any styling:

1. Inspect the Omaflix source code.
2. Identify its theme architecture and theme-switching mechanism.
3. Identify how theme colors are exposed through CSS variables or other configuration.
4. Identify how components respond to theme changes.
5. Reuse the existing implementation wherever possible.

Do not independently recreate the theme system.

Do not introduce a separate collection of hardcoded color palettes that duplicates Omarchy's existing functionality.

### 2.2 Dynamic Theme Support

OmaMuse must respect the currently selected Omarchy theme.

Requirements:

- Colors must update when the active Omarchy theme changes.
- Backgrounds, borders, text, buttons and interactive states must use the active theme.
- Avoid hardcoded colors in application components.
- Use the existing theme variables and conventions.
- Ensure adequate contrast across supported themes.

Theme compatibility must be considered throughout development, not added as a final polishing step.

### 2.3 Theme Compatibility

The application should work with the Omarchy themes supported by the reused Omaflix implementation.

Do not assume that a single dark color palette represents all Omarchy themes.

### 2.4 Theme Selection Behavior

OmaMuse always follows the active Omarchy theme. There is no in-app light/dark switch, theme picker, or pinned manual theme in V1.

- If the active Omarchy theme can be read, its resolved palette is used and updated live when the desktop theme changes.
- If Omarchy's theme state is absent, unreadable or invalid, OmaMuse automatically falls back to the bundled Tokyo Night palette so the window is never unstyled or unreadable.
- The theme icon shown in `references/1-main` is not part of OmaMuse; theme selection belongs to Omarchy.
- Do not persist a competing theme selection in OmaMuse settings.

The verified mechanism and token mapping are reused from Omaflix: `~/.local/state/omarchy/current/theme.name` and `theme/colors.toml`, resolved through `omarchy-theme-color`, polled cheaply for changes and refreshed on focus/visibility.

---

## 3. Typography

### Primary Font

Use the currently configured Omarchy monospace system font whenever possible.

### How the Font Is Resolved

Fontconfig is the canonical source of truth for the active Omarchy font (`omarchy font current` resolves `fc-match monospace`). OmaMuse detects the primary family using the same rule: run `fc-match monospace -f '%{family}\n'` and take the first comma-separated family. The resolved family is applied through a CSS custom property (e.g. `--font-primary`).

On the current machine this resolves to `JetBrainsMono Nerd Font` (aliases include `JetBrainsMono NF` and `JetBrains Mono`). The resolution must not assume the family is literally named `JetBrains Mono`.

### Default Fallback

JetBrains Mono family.

JetBrains Mono (including its Nerd Font family names) is already installed on Omarchy systems and should be used as the default fallback:

`"<detected Omarchy family>", "JetBrainsMono Nerd Font", "JetBrainsMono NF", "JetBrains Mono", ui-monospace, monospace`

Refresh the resolved font on app focus and when Omarchy's font configuration changes. Do not hardcode a different UI font such as Inter.

### Typography Principles

- Prefer monospace typography.
- Maintain consistent font sizing and hierarchy.
- Use restrained font weights.
- Keep metadata compact and readable.
- Avoid unnecessarily decorative typography.
- Do not bundle additional fonts without a clear technical reason.

Typography should remain consistent across navigation, galleries, metadata panels, dialogs and settings.

---

## 4. Main Application Layout

Visual reference: `references/1-main`

The main application interface consists of four primary areas.

### 4.1 Navigation Rail

A narrow vertical navigation rail positioned at the far left.

Responsibilities:

- Main library navigation.
- Search access.
- Settings access.
- Other essential application-level navigation.

Design requirements:

- Minimal icon-based navigation.
- Subtle separators.
- Clear active-state indication.
- Tooltips for navigation icons.
- Consistent spacing and icon sizing.

### 4.2 Explorer Sidebar

A persistent sidebar positioned immediately to the right of the navigation rail.

Responsibilities:

- Browse collections.
- Browse folders.
- Display nested folder structures.
- Display image counts (collection counts include all folders; folder counts include all subfolders).
- Access favorites.
- Organize visual references.

In V1, collections are flat and folders provide the hierarchy inside a collection.

The sidebar should support:

- Expandable and collapsible folders.
- Nested folders within a single collection.
- Clear selection states.
- Contextual actions.
- Folder creation and management.

Collections are not nested in V1; an image belongs to exactly one collection. `/` and `Ctrl+F` focus the gallery search field.

The sidebar should remain visually compact and should not compete with the image gallery.

### 4.3 Main Content Area

The largest portion of the application window.

Responsibilities:

- Display the selected collection or library.
- Render images in a Pinterest-style masonry layout.
- Provide sorting and filtering controls.
- Display the current navigation context.

The main gallery must use a genuine masonry layout.

Requirements:

- Preserve original image aspect ratios.
- Avoid forcing images into uniform dimensions.
- Maintain consistent spacing between cards.
- Support vertical and horizontal images.
- Load image thumbnails efficiently.
- Support smooth scrolling.
- Adapt the number of columns to the available window width.

Image cards should prioritize visual content.

Optional card information:

- Image title.
- Resolution.
- Relevant metadata.
- Favorite indicator.

Hover interactions may expose additional actions without permanently cluttering the gallery.

### 4.4 Top Toolbar

Positioned above the main gallery.

Responsibilities:

- Current collection or navigation context.
- Search.
- Sorting.
- View-related actions.
- Filtering access.

Keep the toolbar compact and consistent with Omarchy's interface conventions.

---

## 5. Image Detail Viewer

Visual reference: `references/2-openedImage`

Clicking an image opens an integrated image detail viewer within the main application window.

Do not open a separate application window for ordinary image previews.

The viewer consists of two primary areas.

### 5.1 Main Image Area

The image occupies most of the available window space.

Requirements:

- Center the image within the viewing area.
- Preserve its aspect ratio.
- Scale it to fit the available space.
- Use a theme-compatible background.
- Support previous and next image navigation.
- For multi-image sets, present a restrained horizontal carousel: one image at a time, overlay prev/next arrows, a `1 / N` position indicator in the top bar, a compact thumbnail strip beneath the stage, keyboard Left/Right movement within the set, horizontal wheel/touchpad and touch swipe navigation where supported. Keep the stage and inspector layout unchanged and responsive.
- Support keyboard navigation.
- Provide a close action.
- Allow opening the image at full native resolution inside the viewer (`Open Full`). In V1 this is an in-app full-resolution view; do not launch an external image viewer or hand the file to another program.
- Support Export/Download via a destination save dialog.

Keyboard interactions:

| Key | Action |
|---|---|
| Escape | Close viewer |
| Left Arrow | Previous image |
| Right Arrow | Next image |
| Enter | Open/toggle full-resolution view |

Avoid unnecessary interface elements around the image.

### 5.2 Right Metadata Inspector

A persistent information panel positioned on the right side.

The panel should resemble a compact technical asset inspector.

It must display:

**File information**

- Original filename.
- Image title.
- Description.
- Local storage path.
- Resolution.
- File size.
- File format.

**Visual metadata**

- Tone: dark or light.
- Dominant color.
- Visual theme.
- Design scheme.

**Organization**

- Tags.
- Associated collection.
- Favorite status.

Metadata should be clearly separated into compact sections.

For image sets, distinguish shared set metadata from current-image metadata:

- **Set** section: title/description, member count, collection, folder, visual theme, design scheme, favorite and shared tags.
- **Current image** section: filename, path, resolution, size, format, tone, dominant color and the current image palette.

Do not duplicate shared set fields inside each member's current-image facts.

Requirements:

- Independent vertical scrolling.
- Editable user-defined metadata.
- Consistent label and value alignment.
- Truncated long paths with access to the full value.
- Copyable file paths and relevant values.

### 5.3 Viewer Actions

Provide actions near the bottom of the inspector:

- Download / Export: save a copy to a user-selected location.
- Open Full: open the image at native resolution inside the viewer (in-app; never launches an external program in V1).
- Edit: modify title, description, tags, visual theme and design scheme (for a set, these are shared set fields).
- Manage set (sets only): opens the set manager dialog for title/rename, cover selection, ordering, adding/removing images and deleting the set.
- Remove from set (sets only, in the current-image section): detach the current image with confirmation; keep it as a single-image entry.
- Delete: remove the image from the library, with confirmation. For sets this is "Delete set" and removes the whole set after confirmation.

Destructive actions must be clearly distinguished from ordinary actions and use the theme's danger token rather than a hardcoded color.

---

## 6. Color Palette Visualization

The image detail viewer must include an automatically extracted color palette.

Display up to 16 representative colors in a compact grid (targeting 16 when the image contains enough distinct colors; images with fewer distinct colors show only the colors they have). The dominant color is palette position 0.

Requirements:

- Extract representative colors from the original image using a deterministic local algorithm.
- Order colors deterministically (palette position defines display order).
- Display colors as clickable swatches.
- Clicking a swatch copies its HEX value.
- Hovering over a swatch reveals its HEX value.
- Provide visual feedback when a value is copied.

Palette extraction should be deterministic and performed locally on a downsampled copy, excluding fully transparent pixels.

Do not require external APIs or AI services.

The palette component must respect the current Omarchy theme.

---

## 7. Image Cards and Gallery Interactions

Image cards should remain visually lightweight.

Requirements:

- Subtle borders or separators.
- Theme-aware hover states.
- Smooth but restrained transitions.
- Clear selection indication.
- Favorite interaction.
- Contextual actions where appropriate.

Multi-image sets use the cover thumbnail only, with a subtle stacked-image icon and member count overlay (the cover replaces the image, never a collage/grid). Their caption shows the set title (or "Untitled set") and member count/dominant color. Single-image cards remain visually unchanged. Use the shared theme tokens, compact type scale and restrained chrome for set management (rename, cover, order, add/remove, delete) rather than introducing a new visual language.

Avoid excessive shadows, gradients, rounded containers or decorative effects.

The images themselves should remain the primary visual focus.

---

## 8. Search and Filtering Interface

Search and filtering controls must follow the same design language.

The interface should support:

- Search by title, filename, description and tags.
- Filter by collection, folder and favorites via the explorer/navigation scope.
- Filter by image resolution (longest-edge presets ≥4K / ≥1080p / ≥720p), image format, tone, dominant color, visual theme, design scheme and tag.
- Sort by recently imported, recently modified, filename, dimensions and file size.

Search lives in the top toolbar; filters and sorting live in a compact horizontal bar below it (with horizontal scrolling on narrow windows). Active filter count/clear controls appear in the explorer footer and filter bar. The explorer includes a Tags section with counts and create/rename/delete actions. Filters should remain compact and accessible without occupying excessive screen space. On narrow windows the filter controls wrap onto additional rows instead of disappearing off-screen.

Keyboard shortcuts include `/` and `Ctrl+F` (focus search), `Ctrl+O` (import), `Ctrl+,` (settings), `Escape` (close/blur), and viewer `Left`/`Right` navigation and `Enter` full-resolution toggle. Shortcuts must not fire while a dialog or the viewer is open, or conflict with Hyprland/Omarchy bindings.

---

## 9. Components and UI Consistency

Prefer reusable components for:

- Navigation rail.
- Explorer sidebar.
- Folder tree.
- Gallery toolbar.
- Masonry grid.
- Image card.
- Search input.
- Filter controls.
- Metadata inspector.
- Color palette.
- Set manager dialog (rename, cover, reorder, add/remove images, delete confirmation).
- Context menus.
- Dialogs.
- Tooltips.

Reuse existing Omaflix components where appropriate.

Avoid duplicating components or introducing unnecessary UI libraries.

Icon conventions follow Omaflix: compact inline SVG components using `currentColor` and a consistent stroke style. Do not add an icon-library dependency when the needed icon can be implemented in the same inline style.

---

## 10. Interaction and Motion

Interactions should feel immediate and predictable.

Guidelines:

- Prefer short transitions.
- Avoid excessive animations.
- Use subtle hover feedback.
- Maintain consistent focus states.
- Support keyboard navigation.
- Ensure dialogs and menus are easy to dismiss.
- Avoid unnecessary loading animations.

Performance and responsiveness take priority over decorative motion.

---

## 11. Responsive Window Behavior

OmaMuse is a desktop-first application designed for Omarchy.

It should adapt to different desktop window sizes.

Requirements:

- Sidebar widths should be adjustable or sensibly constrained.
- Masonry columns should adapt to available space.
- The image viewer should preserve usable image space.
- The metadata inspector should remain readable.
- Narrow windows should gracefully reduce gallery columns.

Do not prioritize mobile or touch-oriented layouts.

---

## 12. Accessibility and Usability

Requirements:

- Keyboard-accessible controls.
- Visible focus indicators.
- Readable text contrast.
- Tooltips for icon-only actions.
- Clear error and success feedback.
- Predictable keyboard shortcuts.
- Appropriate confirmation for destructive actions.

---

## 13. Visual Reference Guidelines

Two reference screenshots are provided in the project's `references/` directory.

### `1-main`

The reference for:

- Main application layout.
- Left navigation rail.
- Explorer sidebar.
- Image collections.
- Masonry gallery.
- Top toolbar.
- Filters and navigation.

### `2-openedImage`

The reference for:

- Image detail viewer.
- Large image preview.
- Right-side metadata inspector.
- File information.
- Tags.
- Color palette.
- Viewer actions.

These references establish the intended layout and interaction direction.

They should not be treated as pixel-perfect specifications.

The reference is a wallpaper manager with fixed dark styling; OmaMuse adapts the layout to a general visual inspiration library and follows the active Omarchy theme rather than copying the reference palette or wallpaper-specific categories.

### Reference Extras — V1 Decisions

- **Status bar:** included as a compact status bar (library count/context and active theme slug; no fake data).
- **Sidebar filter summary:** sidebar filter controls and compact filter rows appear only when backed by real filtering; they are not decorative placeholders.
- **`/` shortcut:** supported alongside `Ctrl+F` to focus search.
- **Theme/sun icon:** omitted; OmaMuse always follows the active Omarchy theme.
- **Card badges:** optional and only shown when backed by real metadata (for example tone); never invented.

The final implementation must adapt these concepts to Omarchy's existing design language and theme infrastructure.

---

## 14. Non-Negotiable Design Rules

1. OmaMuse is exclusively designed for Omarchy.
2. Reuse Omaflix's existing Omarchy theme implementation.
3. Respect the currently active Omarchy theme; do not add an in-app theme override. Tokyo Night is only an automatic fallback.
4. Use the configured Omarchy monospace system font, resolved via fontconfig, with the JetBrains Mono family as fallback.
5. Maintain a consistent Omarchy visual identity.
6. Preserve the image-first design philosophy.
7. Keep the left navigation and explorer sidebar.
8. Use a genuine masonry gallery.
9. Keep the image detail viewer integrated into the main window.
10. Maintain the right-side metadata inspector.
11. Avoid unnecessary visual decoration.
12. Avoid duplicating existing theme or component infrastructure.
13. Keep single-image cards/viewer unchanged; set cards use cover thumbnail + subtle stacked icon/count, and set viewers separate shared Set info from Current image info.

**The ultimate objective is for OmaMuse to feel like a natural, native member of the Omarchy desktop ecosystem.**
