# Omarchy theme integration

OmaMuse follows the Omarchy theme and configured monospace font in force. This document records the verified mechanism reused from Omaflix, the OmaMuse font extension, the token mapping, fallback behavior and remaining limitations.

## Authoritative source

Omarchy keeps the **active** theme in its state directory, separate from the installed-theme catalogue in `~/.config/omarchy/themes/`:

| Path | Role |
|---|---|
| `~/.local/state/omarchy/current/theme.name` | Active theme slug (e.g. `omalaunch-dusk`) |
| `~/.local/state/omarchy/current/theme/colors.toml` | Resolved palette of the active theme |

These paths were confirmed against the installed `/usr/share/omarchy/bin/omarchy-theme-set` and `omarchy-theme-current`, and re-verified on Omarchy 4.6.2 with `omalaunch-dusk` active.

Colors are read through Omarchy's own resolver rather than by parsing `colors.toml` alone:

```bash
omarchy-theme-color --file ~/.local/state/omarchy/current/theme/colors.toml --all
```

If the binary is missing, the adapter parses `colors.toml` directly and lets the UI mapping fill gaps. Nothing under `~/.config/omarchy/` or `~/.local/state/omarchy/` is ever written, and no elevated privileges are used.

## Implementation

Reused and adapted from Omaflix:

- `src-tauri/src/omarchy.rs` — read-only Tauri commands:
  - `omarchy_palette` returns `{ available, theme, mode, revision, source, colors }`.
  - `omarchy_theme_revision` returns the cheap change token.
  - `omarchy_font` returns the configured monospace family resolved via `fc-match monospace -f '%{family}\n'` (same rule as `omarchy-font-current`), or `JetBrains Mono` when unavailable/unusable.
  - `OMAMUSE_OMARCHY_STATE_DIR` overrides the state directory for fixtures and tests; the app never sets it.
- `src/features/settings/omarchyBridge.ts` — IPC calls; resolves to `null` outside Tauri (`npm run dev`).
- `src/features/settings/themeTokens.ts` — pure palette → CSS custom property mapping. No DOM, Tauri or I/O.
- `src/features/settings/useTheme.ts` — fetches palette and font, polls the revision every 2.5 s, refreshes on focus/visibility, and paints tokens/font/`color-scheme`.

### Token mapping

The palette keys Omarchy publishes (16 are forwarded) map onto the same custom properties the bundled Tokyo Night fallback defines:

| Token | Source |
|---|---|
| `--bg` | `background` |
| `--bg-deep` | `darker_background`, else `dark_background`, else 20% toward black |
| `--surface` | `lighter_background`, else 7% of `foreground` mixed into `background` |
| `--surface-2`, `--surface-hover` | 8% / 14% of `foreground` into `--surface` |
| `--text` | `foreground` |
| `--text-dim` | `light_foreground`, else 15% toward background |
| `--muted` | `muted`, else 45% of the way from `foreground` to `background`; lifted toward `foreground` in 15% steps until ≥3:1 against `--bg` and `--bg-deep` |
| `--muted-2` | 30% of `foreground` into `--muted` |
| `--border`, `--border-strong` | 18% / 30% of `foreground` into `background` |
| `--accent` | `accent`, else `cyan`, else `blue`, else `foreground` |
| `--accent-2` | `magenta`, else `--accent` |
| `--accent-soft` | `--accent` at 14% alpha |
| `--focus` | `cyan`, else `--accent` |
| `--ok`, `--warn`, `--bad` | `green`, `yellow`/`orange`, `red` |
| `--brand-bg` | `darker_background`, else 50% toward black |
| `--shadow` | Fixed `rgb(0 0 0 / 0.45)` |

Where Omarchy exposes no equivalent, values are mixed from the palette rather than invented. A palette whose foreground/background contrast falls below 3:1 is treated as unusable and the UI falls back to Tokyo Night.

### Font handling

- The detected family is applied through `--font-primary`; the CSS value is:
  `"<detected family>", "JetBrainsMono Nerd Font", "JetBrainsMono NF", "JetBrains Mono", ui-monospace, monospace`
- The family string is validated in Rust before reaching CSS (single family, bounded length, rejects control characters/quotes/braces/semicolons/angle brackets).
- The revision string also includes the mtime of `~/.config/fontconfig/fonts.conf` when present, so `omarchy font set` changes made while the window is open trigger a reload on the next poll; focus/visibility also reloads font and palette.

### Change detection

The revision string combines the theme slug, mtimes of `theme.name`, `colors.toml` and (when present) `~/.config/fontconfig/fonts.conf`. The UI polls `omarchy_theme_revision` every 2.5 s and only re-fetches palette/font when the revision moves. It also refreshes on window focus/visibility.

Polling is reused from Omaflix deliberately: Omarchy exposes no documented change signal, this adds no dependency, and two `stat` calls per poll are cheap.

## Fallback behavior

1. Omarchy readable with a usable palette/font → active Omarchy palette and configured font.
2. Omarchy absent/unreadable/incomplete or palette contrast unusable → bundled Tokyo Night (`data-theme="tokyo-night"`) and JetBrains Mono family stack.

There is no in-app theme override or pinned manual theme in OmaMuse V1.

## Limitations

- **Native window chrome stays dark.** `src-tauri/tauri.conf.json` pins the window `theme` to `Dark` and a fallback `backgroundColor`, so a light Omarchy theme still gets dark decorations and dark first paint. In-app content follows the light palette (`color-scheme: light`).
- **Up to one poll of lag** (2.5 s) after an Omarchy switch; focus/visibility refreshes immediately.
- **Mid-switch race.** `omarchy-theme-set` swaps `current/theme` and writes `theme.name` in two steps; a poll landing between them can pair the new palette with the old slug for one tick. Both files are in the revision, so the next tick corrects it.
- **Hidden windows** may have timers throttled by WebKit; the focus refresh covers a switch made while the app was in the background.
- **Muted text contrast.** `--muted` is contrast-adjusted toward `foreground` until it reaches ≥3:1 against both `--bg` and `--bg-deep` (verified against the `catppuccin-latte` light fixture). Other derived tokens such as borders and `--text-dim` still use palette values/mixes without per-token contrast enforcement.
- **Font config without `~/.config/fontconfig/fonts.conf`.** On this machine the configured font currently comes from fontconfig defaults (file absent). Changes made by editing other fontconfig files may only appear after focus refresh; `omarchy font set` writes the user file and is covered by the revision.
- **`backdrop-filter` is avoided** due to the verified WebKitGTK 2.54 memory/CPU crash.

## Verification

Verified in Phase 1 on Omarchy 4.6.2 / Wayland:

- `npm run typecheck` and `npm run build` pass.
- `cargo test` passes all unit and integration tests, including the theme adapter tests (parsing, resolver, slug validation, revision, mode, font sanitization, live palette structural check, font command), migration tests and database/storage integration tests.
- `npm run desktop` launches the OmaMuse window on Wayland; the rendered shell uses the active theme colors and the status bar/settings report `omalaunch-dusk` and the configured font.
- Live theme switching and a light-theme window check were not re-run in this pass to avoid changing Omarchy configuration; the adapter/polling code is reused unchanged from Omaflix, where they were verified. They remain manual checks for Phase 7/8 regression passes.
