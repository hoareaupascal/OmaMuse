# Installing, Upgrading and Backing Up OmaMuse

**Version:** 1.0.0  
**Target:** Omarchy Linux (Arch-based, Wayland)

OmaMuse is a local-first, offline desktop application. It requires no account, server, cloud service or network connection at runtime.

## 1. Release Artifacts

Built on Omarchy 4.6.2 with Node.js 26.14.0 and Rust 1.100.1 using `npm run desktop:build`:

| Artifact | Path | Size |
|---|---|---|
| AppImage | `src-tauri/target/release/bundle/appimage/OmaMuse_1.0.0_amd64.AppImage` | 101.59 MiB |
| Debian package | `src-tauri/target/release/bundle/deb/OmaMuse_1.0.0_amd64.deb` | 3.53 MiB |
| Release binary | `src-tauri/target/release/omamuse` | ~7.8 MiB |

The `.deb` contains:

- `/usr/bin/omamuse`
- `/usr/share/applications/OmaMuse.desktop` (`Name=OmaMuse`, `Exec=omamuse`, `Icon=omamuse`, `StartupWMClass=omamuse`)
- icons under `/usr/share/icons/hicolor/{32x32,128x128,256x256@2,512x512}/apps/omamuse.png`

Runtime libraries present on Omarchy and linked/required by the builds: WebKitGTK 4.1, GTK 3, libsoup 3, librsvg, libwebp, SQLite, OpenSSL.

## 2. Installation

### Option A — Portable AppImage (recommended on Omarchy)

```bash
mkdir -p ~/.local/bin
cp src-tauri/target/release/bundle/appimage/OmaMuse_1.0.0_amd64.AppImage ~/.local/bin/omamuse.AppImage
chmod +x ~/.local/bin/omamuse.AppImage
~/.local/bin/omamuse.AppImage
```

If FUSE is unavailable, run with:

```bash
~/.local/bin/omamuse.AppImage --appimage-extract-and-run
```

The AppImage is self-contained and does not install a desktop entry automatically. Create one manually if you want OmaMuse in the application launcher (use `Icon=omamuse` and point `Icon` at the extracted icon or your icon path).

### Option B — Run the release binary directly

```bash
./src-tauri/target/release/omamuse
```

### Option C — Debian package

The Tauri `.deb` is built and valid, but Omarchy is Arch-based so it is not a native package manager install there. Use the AppImage or build from source on Omarchy; the `.deb` can be extracted/inspected for its binary, desktop entry and icons if desired.

### Option D — Build from source

```bash
git clone <repository> omamuse
cd omamuse
npm install
npm run desktop:build
```

Development launch:

```bash
npm run desktop
```

Full checks:

```bash
npm test
npm run typecheck
npm run build
cd src-tauri && cargo test
```

## 3. First Launch and Data Directory

On first launch OmaMuse creates its managed data under the Tauri application data directory:

```text
~/.local/share/dev.omamuse.app/
├── database/
│   └── omamuse.db          SQLite database, WAL/SHM files and migration backups
├── library/
│   └── images/             preserved original images (images/<uuid>.<ext>)
├── thumbnails/             gallery thumbnails (<uuid>.webp, max edge 512px)
├── previews/               viewer previews (<uuid>.webp, max edge 2048px)
├── cache/                  regenerable cache
└── tmp/                    import staging / interrupted delete recovery (cleaned at startup)
```

WebKit cache/storage folders (`CacheStorage`, `WebKitCache`, `storage`, etc.) also live in the same directory and are not user data.

- Original images are copied into `library/images/`; source files outside OmaMuse are never modified or deleted.
- The database stores relative storage keys (`images/<uuid>.<ext>`), never absolute paths.
- The app follows the active Omarchy theme and configured monospace font automatically; no theme setting is stored by OmaMuse.
- No network access is required.

## 4. Upgrades and Automatic Migration Backups

Replace the AppImage/binary with the new release and launch it. On startup:

1. The managed storage layout is ensured and stale files in `tmp/` are removed.
2. SQLite migrations are applied in order. Each migration runs in a transaction with its `user_version` bump.
3. Before upgrading an existing database (`user_version > 0`), a consistent snapshot is written next to it as `database/omamuse.backup-v<from-version>-<timestamp>.db` using `VACUUM INTO`.
4. Migration 3 (`image_sets`, `image_set_members`, `image_set_tags`) is additive and preserves all existing single-image rows; upgrading from schema v1/v2 keeps your library intact and creates the backup snapshot first.
5. If a migration fails, that migration rolls back and no `user_version` bump is committed.

Migration backups are not deleted automatically. They can be removed manually once a new version has been verified.

## 5. Backup and Recovery

### What to back up

The reliable backup is the **entire app data directory copied while OmaMuse is closed**:

- **Required:** `database/` (SQLite database and WAL/SHM at a consistent point) and `library/images/` (originals).
- **Recommended:** `thumbnails/` and `previews/` (so a restore is immediately complete without regenerating derivatives).
- **Not required:** `cache/`, `tmp/`, WebKit cache/storage folders.

Manual derivative regeneration exists in the backend (`regenerate_image_derivatives`) but has no bulk UI in V1; keeping thumbnails/previews in the backup is recommended.

### Backup

Quit OmaMuse first, then:

```bash
mkdir -p ~/Backups/omamuse
cp -a ~/.local/share/dev.omamuse.app \
  ~/Backups/omamuse/dev.omamuse.app-$(date +%F)
```

### Restore

Quit OmaMuse first, then restore the full directory:

```bash
rm -rf ~/.local/share/dev.omamuse.app
cp -a ~/Backups/omamuse/<backup-directory> \
  ~/.local/share/dev.omamuse.app
```

Launch OmaMuse and verify the library and collections appear. The database integrity can be checked with:

```bash
sqlite3 ~/.local/share/dev.omamuse.app/database/omamuse.db "PRAGMA integrity_check;"
```

### Restoring an individual automatic migration backup

If you only copy a `omamuse.backup-v*.db` file into `database/omamuse.db`, make sure the app is closed and remove any old `omamuse.db-wal` and `omamuse.db-shm` files first, otherwise SQLite may combine stale WAL content with the restored file:

```bash
rm -f ~/.local/share/dev.omamuse.app/database/omamuse.db-wal \
      ~/.local/share/dev.omamuse.app/database/omamuse.db-shm
cp ~/.local/share/dev.omamuse.app/database/omamuse.backup-v1-<timestamp>.db \
   ~/.local/share/dev.omamuse.app/database/omamuse.db
```

## 6. Recovery Behavior Built Into V1

- **Interrupted imports:** originals are staged in `tmp/`, then atomically moved; derivative writes are atomic; DB inserts happen in one transaction. On any failure, staged/committed/derivative files created by the import are cleaned up. Stale `tmp/` files are removed at the next startup.
- **Interrupted deletes:** managed files are renamed into `tmp/` first; if the DB delete fails, files are restored; on success staged files are removed. Failed files are cleaned up at startup.
- **Missing originals / broken images:** the viewer/card shows a fallback instead of crashing; export/delete report a clear error if a managed file is missing.
- **Corrupted/unsupported imports:** rejected individually with a readable per-file message without affecting other files.
- **Database migration failure:** migration rolls back; pre-upgrade backup remains available.
- **Missing derivative files:** gallery/viewer show a fallback for that image; restore thumbnails/previews from backup or use the regeneration service/command.

## 7. V1.0.0 Verification Summary

Verified on Omarchy 4.6.2 (Wayland/Hyprland), isolated `XDG_DATA_HOME` for clean test runs:

- Production build succeeded:
  - `OmaMuse_1.0.0_amd64.deb` (3.53 MiB), desktop entry validated.
  - `OmaMuse_1.0.0_amd64.AppImage` (101.59 MiB).
- Extracted `.deb` binary launched successfully with a fresh data directory; DB `user_version = 2`, `PRAGMA integrity_check = ok`; expected data directories created.
- AppImage launched with `--appimage-extract-and-run` on a fresh data directory; same data/schema verification.
- Restored an isolated library from a copied app-data backup and launched the AppImage against it: library, collections, tags and thumbnails restored intact; DB integrity `ok`.
- Upgraded an existing schema v1 database to v2 with pre-upgrade backup file created and legacy data preserved.
- Light theme compatibility verified via an isolated `catppuccin-latte` fixture (`OMAMUSE_OMARCHY_STATE_DIR`), including contrast-aware muted text.
- Automated checks: **54 Rust tests** and **14 frontend Vitest tests** pass; strict TypeScript and Vite production build pass.
- Performance test with 1,000 seeded images: seeding ~146ms, query suite ~34ms on this machine.

## 8. Known Limitations in V1.0.0 / Post-V1 Image Sets

- Search uses parameterized SQLite `LIKE` substring matching (no FTS5 ranking/prefix search yet).
- AVIF input is recognised but rejected; JPEG, PNG, WebP and GIF (static first frame) are supported. No video.
- Full-resolution viewing reads the managed original through the local protocol into memory; very large originals may be slow/memory-heavy. No zoom/pan.
- Viewer navigation wraps within the loaded result page and auto-loads more near the end.
- Collections are flat; deleting a non-empty collection is refused until emptied. Folder reordering and drag-and-drop organization are not implemented (collection Move up/down is).
- Tag editing is comma-separated plus suggestion chips in the metadata editor; bulk tag operations are not implemented.
- Multi-image sets require at least two images; removing from a two-image set dissolves it into a single-image entry (shared metadata inherited by the remaining image). Gallery pagination counts one card per set while explorer collection/folder counts still count each member image. Sets cannot be reordered against each other beyond the existing gallery sort modes.
- Thumbnails/previews are not automatically regenerated if missing; restore from backup or use the regeneration command/service.
- No auto-update, code signing, arm64 build or `.desktop` integration for the raw AppImage. The `.deb` installs a desktop entry; Omarchy users should use the AppImage or build from source.
- The AppImage is ~102 MiB because it carries WebKitGTK expectations and is uncompressed beyond squashfs.
- GUI-level manual testing was performed for gallery rendering, viewer open/navigation/close, search/filter/tag UI and light/dark themes; some secondary actions (native picker/drag-drop, export save dialog, palette/fact click-to-copy, metadata edit submit, delete confirmation) are covered by backend integration tests/build checks rather than full GUI automation.
