//! Read-only adapter for the Omarchy theme and font in force on this machine.
//!
//! Reused and adapted from Omaflix's verified theme layer. Omarchy publishes
//! the active theme in two places and this module treats them as the source of
//! truth (never the theme directory listing):
//!
//! * `~/.local/state/omarchy/current/theme.name` — the theme slug, e.g.
//!   `omalaunch-dusk`. That slug is what the app shows as the theme name.
//! * `~/.local/state/omarchy/current/theme/colors.toml` — the resolved palette
//!   for the active theme.
//!
//! Colours are resolved through `omarchy-theme-color --file <colors.toml>
//! --all` because Omarchy's own resolver applies the alias/fallback cascade
//! every other consumer uses; if that binary is unavailable the file is parsed
//! directly instead and the missing keys are left for the UI mapping to fill
//! in.
//!
//! The configured font is resolved the same way `omarchy-font-current` does:
//! fontconfig is the source of truth (`fc-match monospace`).
//!
//! Nothing here writes to disk, and nothing runs when the app is not asked for
//! a palette or font. A failed lookup is not an error: it reports
//! `available: false` / a fallback family so the UI can degrade safely.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

use serde::Serialize;

/// Palette keys the UI mapping relies on. Omarchy themes are free to omit any
/// of them; the TypeScript mapping fills the gaps from its one token layer.
const WANTED_KEYS: [&str; 16] = [
    "accent",
    "background",
    "bright_foreground",
    "cyan",
    "dark_background",
    "darker_background",
    "foreground",
    "green",
    "light_foreground",
    "lighter_background",
    "magenta",
    "mode",
    "muted",
    "red",
    "yellow",
    "orange",
];

/// Last-resort monospace family when fc-match is absent or returns something
/// unusable. The UI layers the rest of the JetBrains Mono family stack on top.
const FALLBACK_FONT_FAMILY: &str = "JetBrains Mono";

#[derive(Debug, Clone, Serialize)]
pub struct OmarchyPalette {
    /// False when Omarchy is absent, unreadable, or reports no active theme.
    pub available: bool,
    /// Theme slug, e.g. `omalaunch-dusk`.
    pub theme: Option<String>,
    /// `dark` or `light`, derived from the palette itself.
    pub mode: String,
    /// Cheap change token: the UI polls this instead of the palette.
    pub revision: String,
    /// `cli`, `file` or `none` — how the palette was obtained.
    pub source: String,
    pub colors: BTreeMap<String, String>,
}

impl OmarchyPalette {
    fn unavailable(revision: String) -> Self {
        Self {
            available: false,
            theme: None,
            mode: "dark".to_string(),
            revision,
            source: "none".to_string(),
            colors: BTreeMap::new(),
        }
    }
}

#[derive(Debug)]
struct Cached {
    revision: String,
    colors: BTreeMap<String, String>,
    source: String,
    mode: String,
}

fn cache() -> &'static Mutex<Option<Cached>> {
    static CACHE: OnceLock<Mutex<Option<Cached>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// `~/.local/state/omarchy/current`, honouring `OMAMUSE_OMARCHY_STATE_DIR` so
/// the parser can be exercised against fixtures.
fn state_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("OMAMUSE_OMARCHY_STATE_DIR") {
        return Some(PathBuf::from(dir));
    }
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".local/state/omarchy/current"))
}

/// `omarchy font set` writes this file; its mtime is folded into the revision
/// so a font change made while the window is open is picked up by the poll.
fn font_config_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".config/fontconfig/fonts.conf"))
}

fn slug_is_valid(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 64
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn read_slug(state: &Path) -> Option<String> {
    let raw = fs::read_to_string(state.join("theme.name")).ok()?;
    let slug = raw.trim();
    slug_is_valid(slug).then(|| slug.to_string())
}

fn mtime_marker(path: &Path) -> String {
    match fs::metadata(path).and_then(|meta| meta.modified()) {
        Ok(time) => match time.duration_since(UNIX_EPOCH) {
            Ok(delta) => format!("{}.{}", delta.as_secs(), delta.subsec_nanos()),
            Err(_) => "0.0".to_string(),
        },
        Err(_) => "-".to_string(),
    }
}

/// Changes whenever Omarchy switches theme, rewrites the active palette, or
/// updates the configured monospace font.
fn revision_of(state: &Path, slug: &str) -> String {
    let font_marker = font_config_path()
        .map(|path| mtime_marker(&path))
        .unwrap_or_else(|| "-".to_string());
    format!(
        "{}|{}|{}|{}",
        slug,
        mtime_marker(&state.join("theme.name")),
        mtime_marker(&state.join("theme/colors.toml")),
        font_marker
    )
}

fn value_is_plausible(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(c, '#' | '(' | ')' | ',' | '.' | '_' | '+' | '/' | '%' | '-' | ' ')
        })
}

fn insert_color(map: &mut BTreeMap<String, String>, key: &str, value: &str) {
    if value_is_plausible(value) {
        map.insert(key.to_string(), value.to_string());
    }
}

/// `omarchy-theme-color --file <path> --all` prints `key<TAB>value` for every
/// resolved key. Passing the file explicitly means the resolved palette always
/// belongs to the theme this module inspected, even when the state directory
/// is overridden for fixtures.
fn colors_from_cli(path: &Path) -> Option<BTreeMap<String, String>> {
    let output = Command::new("omarchy-theme-color")
        .arg("--file")
        .arg(path)
        .arg("--all")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    let mut colors = BTreeMap::new();
    for line in stdout.lines() {
        let Some((key, value)) = line.split_once('\t') else {
            continue;
        };
        insert_color(&mut colors, key.trim(), value.trim());
    }
    if colors.contains_key("background") && colors.contains_key("foreground") {
        Some(colors)
    } else {
        None
    }
}

fn unquote(value: &str) -> &str {
    let value = value.trim();
    let value = value
        .strip_prefix('"')
        .and_then(|rest| rest.split('"').next())
        .unwrap_or(value);
    let value = value
        .strip_prefix('\'')
        .and_then(|rest| rest.split('\'').next())
        .unwrap_or(value);
    value.trim()
}

/// Fallback used when the Omarchy CLI is not on `PATH`: parse `colors.toml`
/// directly. Only the keys this app consumes are kept, and no alias resolution
/// is attempted — the UI mapping has its own fallbacks.
fn colors_from_file(path: &Path) -> Option<BTreeMap<String, String>> {
    let raw = fs::read_to_string(path).ok()?;
    let mut colors = BTreeMap::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().trim_matches(['"', '\'']).trim();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            continue;
        }
        insert_color(&mut colors, key, unquote(value));
    }
    if colors.contains_key("background") && colors.contains_key("foreground") {
        Some(colors)
    } else {
        None
    }
}

fn normalize_mode(colors: &BTreeMap<String, String>) -> String {
    for key in ["mode", "theme_type"] {
        if let Some(value) = colors.get(key) {
            let value = value.to_ascii_lowercase();
            if value.contains("light") || value.contains("latte") {
                return "light".to_string();
            }
            if value.contains("dark") {
                return "dark".to_string();
            }
        }
    }
    // Fall back to background luminance, the same test Omarchy uses.
    if let Some(hex) = colors.get("background").and_then(|v| parse_hex(v)) {
        let luma = 0.2126 * hex.0 as f32 + 0.7152 * hex.1 as f32 + 0.0722 * hex.2 as f32;
        return if luma > 150.0 { "light" } else { "dark" }.to_string();
    }
    "dark".to_string()
}

fn parse_hex(value: &str) -> Option<(u8, u8, u8)> {
    let value = value.trim().strip_prefix('#')?;
    if value.len() != 6 || !value.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |index: usize| u8::from_str_radix(&value[index..index + 2], 16).ok();
    Some((channel(0)?, channel(2)?, channel(4)?))
}

/// Build the palette without touching the cache. `allow_cli` is false for
/// fixtures, where the live Omarchy CLI would answer for a different theme.
fn collect(state: &Path, allow_cli: bool) -> OmarchyPalette {
    let Some(slug) = read_slug(state) else {
        return OmarchyPalette::unavailable("none".to_string());
    };
    let revision = revision_of(state, &slug);
    let colors_path = state.join("theme/colors.toml");
    let (colors, source) = match allow_cli
        .then(|| colors_from_cli(&colors_path))
        .flatten()
    {
        Some(colors) => (colors, "cli"),
        None => match colors_from_file(&colors_path) {
            Some(colors) => (colors, "file"),
            None => return OmarchyPalette::unavailable(revision),
        },
    };
    let mode = normalize_mode(&colors);
    let colors: BTreeMap<String, String> = colors
        .into_iter()
        .filter(|(key, _)| WANTED_KEYS.contains(&key.as_str()))
        .collect();

    if let Ok(mut guard) = cache().lock() {
        *guard = Some(Cached {
            revision: revision.clone(),
            colors: colors.clone(),
            source: source.to_string(),
            mode: mode.clone(),
        });
    }

    OmarchyPalette {
        available: true,
        theme: Some(slug),
        mode,
        revision,
        source: source.to_string(),
        colors,
    }
}

fn from_cache(revision: &str, slug: &str) -> Option<OmarchyPalette> {
    let guard = cache().lock().ok()?;
    let cached = guard.as_ref()?;
    if cached.revision != revision {
        return None;
    }
    Some(OmarchyPalette {
        available: true,
        theme: Some(slug.to_string()),
        mode: cached.mode.clone(),
        revision: cached.revision.clone(),
        source: cached.source.clone(),
        colors: cached.colors.clone(),
    })
}

/// Clear the memoised palette. Only used by tests.
pub fn forget_cache() {
    if let Ok(mut guard) = cache().lock() {
        *guard = None;
    }
}

fn palette_for(state: &Path) -> OmarchyPalette {
    let Some(slug) = read_slug(state) else {
        forget_cache();
        return OmarchyPalette::unavailable("none".to_string());
    };
    let revision = revision_of(state, &slug);
    from_cache(&revision, &slug).unwrap_or_else(|| collect(state, true))
}

/// The active palette, or an `available: false` report when Omarchy cannot be
/// read. Never fails: the UI always gets an answer.
#[tauri::command]
pub fn omarchy_palette() -> OmarchyPalette {
    match state_dir() {
        Some(state) => palette_for(&state),
        None => OmarchyPalette::unavailable("none".to_string()),
    }
}

/// Cheap poll target: a string that only changes when the theme or font does.
#[tauri::command]
pub fn omarchy_theme_revision() -> String {
    state_dir()
        .and_then(|state| read_slug(&state).map(|slug| revision_of(&state, &slug)))
        .unwrap_or_else(|| "none".to_string())
}

/// Validate the first family from `fc-match` output before it reaches CSS.
fn sanitize_family(raw: &str) -> Option<String> {
    let first_line = raw.lines().next()?.trim();
    let family = first_line.split(',').next()?.trim();
    if family.is_empty() || family.len() > 100 {
        return None;
    }
    if family
        .chars()
        .any(|c| c.is_control() || matches!(c, '"' | '\'' | '\\' | ';' | '{' | '}' | '<' | '>'))
    {
        return None;
    }
    Some(family.to_string())
}

fn font_from_fc_match() -> Option<String> {
    let output = Command::new("fc-match")
        .args(["monospace", "-f", "%{family}\n"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    sanitize_family(&stdout)
}

/// The configured Omarchy monospace family, resolved via fontconfig the same
/// way `omarchy-font-current` does. Falls back to JetBrains Mono when
/// `fc-match` is unavailable or returns something unusable.
#[tauri::command]
pub fn omarchy_font() -> String {
    font_from_fc_match().unwrap_or_else(|| FALLBACK_FONT_FAMILY.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn fixture(name: &str, theme: &str, colors: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("omamuse-omarchy-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("theme")).expect("fixture theme dir");
        fs::write(dir.join("theme.name"), format!("{theme}\n")).expect("fixture theme.name");
        let mut file = fs::File::create(dir.join("theme/colors.toml")).expect("fixture colors");
        file.write_all(colors.as_bytes()).expect("write colors");
        dir
    }

    const SAMPLE: &str = "\
# comment line
mode = \"dark\"
background = \"#03142C\"
foreground = \"#DCE5F5\"
accent = \"#FC8354\"
muted = \"#6880A9\"
red = \"#F4614D\"
green = \"#5EC4D0\"
yellow = \"#FFBE73\"
cyan = \"#6CB4F0\"
magenta = \"#F07F95\"
ignored_key_with_too_many = \"#ffffff\"
not a colour line
";

    #[test]
    fn parses_a_slug_and_palette_from_disk() {
        let dir = fixture("parse", "cobalt-dunes", SAMPLE);
        let palette = collect(&dir, false);
        assert!(palette.available, "fixture should be readable");
        assert_eq!(palette.theme.as_deref(), Some("cobalt-dunes"));
        assert_eq!(palette.mode, "dark");
        assert_eq!(palette.colors.get("background").map(String::as_str), Some("#03142C"));
        assert_eq!(palette.colors.get("accent").map(String::as_str), Some("#FC8354"));
        // Unwanted keys are dropped so the payload stays small and stable.
        assert!(!palette.colors.contains_key("ignored_key_with_too_many"));
        assert!(!palette.colors.contains_key("not a colour line"));
    }

    #[test]
    fn resolves_a_fixture_through_the_omarchy_resolver_when_installed() {
        // Only Omarchy ships omarchy-theme-color. Elsewhere the file parser is
        // the documented fallback, already covered by the tests above.
        if Command::new("omarchy-theme-color")
            .arg("--all")
            .output()
            .is_err()
        {
            return;
        }
        let dir = fixture("cli", "cobalt-dunes", SAMPLE);
        let colors =
            colors_from_cli(&dir.join("theme/colors.toml")).expect("resolved fixture palette");
        assert_eq!(
            colors.get("background").map(String::as_str),
            Some("#03142C")
        );
        assert_eq!(colors.get("accent").map(String::as_str), Some("#FC8354"));
    }

    #[test]
    fn rejects_slugs_that_could_escape_the_theme_directory() {
        for bad in ["../../etc/passwd", "Cobalt Dunes", "", "a/b"] {
            let dir = std::env::temp_dir().join("omamuse-omarchy-bad-slug");
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("dir");
            fs::write(dir.join("theme.name"), bad).expect("write");
            assert_eq!(read_slug(&dir), None, "{bad:?} must not be treated as a slug");
        }
    }

    #[test]
    fn reports_unavailable_without_a_theme_name() {
        let dir = std::env::temp_dir().join("omamuse-omarchy-empty");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let palette = collect(&dir, false);
        assert!(!palette.available);
        assert!(palette.theme.is_none());
        assert!(palette.colors.is_empty());
    }

    #[test]
    fn ignores_a_palette_without_background_or_foreground() {
        let dir = fixture("thin", "cobalt-dunes", "accent = \"#FC8354\"\n");
        assert!(!collect(&dir, false).available);
    }

    #[test]
    fn revision_changes_when_the_palette_changes() {
        let dir = fixture("revision", "cobalt-dunes", SAMPLE);
        let slug = read_slug(&dir).expect("slug");
        let before = revision_of(&dir, &slug);
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(dir.join("theme/colors.toml"), SAMPLE.replace("#FC8354", "#123456"))
            .expect("rewrite");
        let after = revision_of(&dir, &slug);
        assert_ne!(before, after, "a palette rewrite must invalidate the cache key");
    }

    #[test]
    fn derives_mode_from_background_luminance() {
        let light = fixture(
            "light",
            "catppuccin-latte",
            "background = \"#eff1f5\"\nforeground = \"#4c4f69\"\n",
        );
        assert_eq!(collect(&light, false).mode, "light");
        let dark = fixture(
            "dark",
            "cobalt-dunes",
            "background = \"#03142C\"\nforeground = \"#DCE5F5\"\n",
        );
        assert_eq!(collect(&dark, false).mode, "dark");
    }

    #[test]
    fn live_machine_palette_is_well_formed_when_present() {
        // Structural only: the theme on this machine may change at any time.
        let palette = omarchy_palette();
        if !palette.available {
            return;
        }
        let slug = palette.theme.expect("available palette has a slug");
        assert!(slug_is_valid(&slug), "unexpected slug {slug}");
        assert!(matches!(palette.mode.as_str(), "dark" | "light"));
        let background = palette.colors.get("background").expect("background");
        assert!(parse_hex(background).is_some(), "background {background}");
    }

    #[test]
    fn sanitizes_font_family_output() {
        assert_eq!(
            sanitize_family("JetBrainsMono Nerd Font,JetBrainsMono NF\n"),
            Some("JetBrainsMono Nerd Font".to_string())
        );
        assert_eq!(sanitize_family(""), None);
        assert_eq!(sanitize_family("Bad; }"), None);
        assert_eq!(sanitize_family("Bad\"quote"), None);
    }

    #[test]
    fn font_command_always_returns_a_family() {
        assert!(!omarchy_font().trim().is_empty());
    }
}
