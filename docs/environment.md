# Environment findings

Read-only inspection of the target machine during Phase 0/Phase 1. No system packages were installed and no Omarchy configuration was changed.

## Target machine

| Item | Observed |
|---|---|
| OS | Omarchy Linux 4.6.2 (`pacman -Q omarchy` → `omarchy 4.6.2-1`), Arch-based |
| `/usr/share/omarchy/version` | `4.0.0.alpha` (internal version file; do not use it for feature detection) |
| Session | Wayland (`XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-1`, Hyprland) |
| Active theme state | `~/.local/state/omarchy/current/theme.name` = `omalaunch-dusk` |
| Theme palette | `~/.local/state/omarchy/current/theme/colors.toml` present, `mode = "dark"` |
| Theme resolver | `omarchy-theme-color --file <colors.toml> --all` works |
| Current font | `omarchy-font-current` → `JetBrainsMono Nerd Font`; `fc-match monospace` → `JetBrainsMono Nerd Font,JetBrainsMono NF` |
| Font package | `ttf-jetbrains-mono-nerd-basic 3.5.1-2` (no plain `ttf-jetbrains-mono`; `fc-match "JetBrains Mono"` still resolves to the Nerd Font family) |
| User fontconfig | `~/.config/fontconfig/fonts.conf` currently absent (only upgrade backup exists); fontconfig defaults still resolve monospace to JetBrainsMono Nerd Font |
| Shell font size | `~/.config/omarchy/shell.toml` → `[font] base-size = 12` |

## Toolchain

| Tool | Version |
|---|---|
| Node.js | v26.14.0 (satisfies `^20.19.0 \|\| >=22.12.0`) |
| npm | 11.21.3 |
| Other package managers | pnpm, bun, yarn not installed; use npm and one `package-lock.json` |
| Rust | rustc 1.100.1 / cargo 1.100.1 (system Arch packages; no rustup) |
| SQLite | CLI 3.54.1, `sqlite3.pc` 3.54.1, `/usr/include/sqlite3.h` present |
| Compilers | gcc 16.2.1, clang 23.1.5 |
| Tauri CLI | Not installed globally; used via `@tauri-apps/cli` from npm (Omaflix pins `^2.12.4`) |

## Tauri 2 Linux prerequisites

| Library | Version | Status |
|---|---|---|
| webkit2gtk-4.1 | 2.54.3 | present |
| javascriptcoregtk-4.1 | 2.54.3 | present |
| gtk+-3.0 | 3.24.52 | present |
| libsoup-3.0 | 3.8.1 | present |
| librsvg-2.0 | 2.63.4 | present |
| openssl | 4.1.1 | present |

Missing tools to revisit before packaging (Phase 8): `patchelf`, `xvfb-run`, `appimagetool`, `fuse2` (`fuse3` is present). `desktop-file-validate` is present. Nothing was installed during Phase 0/Phase 1.

## Known platform constraints

- **WebKitGTK 2.54 `backdrop-filter`:** Omaflix verified that blurred overlays caused ~100% CPU, ~12 GB RSS, watchdog abort and OOM kill on this platform family. OmaMuse does not use `backdrop-filter`; keep it out unless re-tested in the Tauri window.
- **Vite build target:** `safari15`, matching what WebKitGTK 2.54 supports.
- **Native window chrome:** `src-tauri/tauri.conf.json` pins the window `theme` to `Dark` and a fallback background color, matching Omaflix's known limitation that light Omarchy themes still get dark native decorations/first paint while in-app content follows the active palette.
- **Omarchy version drift:** Omaflix's docs were verified on Omarchy 4.0.5; this machine is 4.6.2. The state paths, resolver and font command were re-verified here and work.

## Phase 2 database dependencies

- `rusqlite 0.44` with the `bundled` SQLite feature is used so the app build is independent of system SQLite headers/runtime. System SQLite 3.54.1 remains present and useful for inspecting the development database with `sqlite3`.
- `uuid` (v4), `thiserror`, `unicode-normalization` and dev-only `tempfile` support stable IDs, typed errors, Unicode-safe tag keys and tests.
- No system packages were installed for Phase 2. Cargo fetched the crates and compiled bundled SQLite with the existing gcc toolchain.

## Phase 3 image processing dependencies

- `image 0.25` built with only `jpeg`, `png`, `webp`, `gif` (no AVIF feature; AVIF is rejected).
- `kamadak-exif` (crate name `exif`) for EXIF metadata/orientation; `image` also provides a decoder orientation fallback.
- `blake3` for streaming content hashes used in duplicate detection.
- `webp 0.3` with `libwebp-sys` using the system libwebp (`pkg-config --modversion libwebp` → 1.6.0 on this machine) for lossy WebP derivative encoding. No new system packages were installed.
- `serde_json` for stored EXIF JSON; `tauri-plugin-dialog 2.9.0` (Rust and npm) for the native multi-file picker, with capability `dialog:allow-open`.

## Phase 4 notes

- No new system packages or crates were required for Phase 4 beyond the existing Phase 3 dependencies and the built-in Tauri URI scheme support.
- The local asset protocol uses `omamuse://localhost/...` (Linux/macOS custom-protocol URL form). The CSP `img-src` was extended with `omamuse:` and no remote image hosts were added.

## Phase 5 notes

- No new system packages or crates were required for Phase 5. Capability `dialog:allow-save` was added for the export destination dialog using the existing `tauri-plugin-dialog`.
- Clipboard copy uses the WebView Clipboard API with a legacy `execCommand('copy')` fallback (`src/lib/clipboard.ts`).

## Phase 6 notes

- No new system packages, crates or Tauri permissions were required for Phase 6. Search uses SQLite `LIKE` with escaped wildcards and bound parameters; FTS5 remains a future optimization.

## Phase 7 notes

- Added dev-only `vitest 5.1.2` for frontend tests (`npm test`). No runtime dependencies, system packages or Tauri permissions changed.
- Light theme compatibility was verified by pointing `OMAMUSE_OMARCHY_STATE_DIR` at a temporary fixture built from `/usr/share/omarchy/themes/catppuccin-latte/colors.toml`; no Omarchy configuration or state was modified.
- Migration `2` was exercised on an existing seeded v1 database in an isolated app-data directory; the pre-upgrade backup was created as expected.

## Phase 8 release verification (v1.0.0)

- Production build: `npm run desktop:build` succeeded on Omarchy 4.6.2 / Node 26.14.0 / Rust 1.100.1, creating `OmaMuse_1.0.0_amd64.deb` (3.53 MiB) and `OmaMuse_1.0.0_amd64.AppImage` (101.59 MiB). Tauri downloaded `linuxdeploy` and the AppImage plugin into the bundle tools cache; no system packages were installed.
- `.deb` metadata: package `oma-muse` 1.0.0 amd64; depends on `libwebkit2gtk-4.1-0`, `libgtk-3-0`; desktop entry validated with `desktop-file-validate`; icons included under hicolor.
- Release binary dynamically links system WebKitGTK 4.1, GTK 3, libsoup 3, JavaScriptCoreGTK 4.1, libwebp and libsqlite; all present on Omarchy.
- Packaged launches verified with isolated `XDG_DATA_HOME`: extracted `.deb` binary and AppImage (`--appimage-extract-and-run`) both launched, created the managed data layout and initialized SQLite schema v2 (`PRAGMA integrity_check = ok`).
- Backup/restore verified: copied an isolated app-data directory, restored into a fresh data root, launched the AppImage and confirmed library/collections/tags/thumbnails restored and DB integrity ok.
- Missing packaging tools in the environment (not required by Tauri's internal bundling/LinuxDeploy path): `patchelf`, `dpkg-deb`, `fuse2`; `ar`, `tar`, `zstd` and `makepkg` are present.

## Repository state at Phase 1 start

The `omamuse/` directory initially contained only `AGENTS.md`, `README.md`, `docs/` and `references/`, with no `.git` repository and no source files. Git was initialized on `main` with approval before Phase 1 work. Omaflix was inspected read-only and not modified.
