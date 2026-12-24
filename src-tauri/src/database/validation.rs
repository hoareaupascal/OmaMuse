use unicode_normalization::UnicodeNormalization;

use crate::error::{AppError, Result};

/// Normalize a `#rrggbb` color to lowercase, rejecting any other format.
pub fn normalize_hex_color(input: &str) -> Result<String> {
    let value = input.trim().to_ascii_lowercase();
    let bytes = value.as_bytes();
    let valid = bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|b| b.is_ascii_hexdigit());
    if !valid {
        return Err(AppError::InvalidInput(format!("invalid hex color: {input}")));
    }
    Ok(value)
}

/// Return `(display_name, normalized_key)` for a tag name.
///
/// Display names are trimmed; lookup keys are trimmed, NFC-normalized and
/// Unicode-lowercased so SQLite's ASCII-only NOCASE is not relied upon.
pub fn normalize_tag_name(input: &str) -> Result<(String, String)> {
    let display = input.trim();
    if display.is_empty() {
        return Err(AppError::InvalidInput("tag name must not be empty".to_string()));
    }
    let normalized: String = display.nfc().collect::<String>().to_lowercase();
    if normalized.trim().is_empty() {
        return Err(AppError::InvalidInput("tag name must not be empty".to_string()));
    }
    Ok((display.to_string(), normalized))
}

pub fn require_non_empty(value: &str, field: &str) -> Result<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput(format!("{field} must not be empty")));
    }
    Ok(trimmed.to_string())
}
