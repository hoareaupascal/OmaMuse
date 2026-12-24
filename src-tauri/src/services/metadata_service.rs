use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use exif::{Exif, In, Reader as ExifReader, Tag};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use serde_json::{Map, Value};

use crate::error::{AppError, Result};

/// Import safety limits. Files and decoded images outside these bounds are
/// rejected with a readable error instead of risking memory exhaustion.
pub const MAX_FILE_BYTES: u64 = 200 * 1024 * 1024;
pub const MAX_IMAGE_PIXELS: u64 = 80_000_000;
pub const MAX_IMAGE_DIMENSION: u32 = 30_000;
const MAX_DECODE_ALLOC: u64 = 768 * 1024 * 1024;
const MAX_EXIF_FIELDS: usize = 256;
const MAX_EXIF_VALUE_CHARS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatInfo {
    pub format: ImageFormat,
    pub extension: &'static str,
    pub mime_type: &'static str,
    pub label: &'static str,
}

/// Map a content-detected image format to stored metadata. AVIF is recognised
/// but explicitly rejected in this build; unsupported formats fail cleanly.
pub fn format_info(format: ImageFormat) -> Result<FormatInfo> {
    match format {
        ImageFormat::Jpeg => Ok(FormatInfo {
            format,
            extension: "jpg",
            mime_type: "image/jpeg",
            label: "JPEG",
        }),
        ImageFormat::Png => Ok(FormatInfo {
            format,
            extension: "png",
            mime_type: "image/png",
            label: "PNG",
        }),
        ImageFormat::WebP => Ok(FormatInfo {
            format,
            extension: "webp",
            mime_type: "image/webp",
            label: "WEBP",
        }),
        ImageFormat::Gif => Ok(FormatInfo {
            format,
            extension: "gif",
            mime_type: "image/gif",
            label: "GIF",
        }),
        ImageFormat::Avif => Err(AppError::Image(
            "AVIF is not supported by this build".to_string(),
        )),
        other => Err(AppError::Image(format!(
            "unsupported image format: {other:?}"
        ))),
    }
}

fn decode_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_ALLOC);
    limits
}

fn validate_dimensions(width: u32, height: u32) -> Result<()> {
    if width == 0 || height == 0 {
        return Err(AppError::Image(
            "image has zero dimensions".to_string(),
        ));
    }
    if width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
        return Err(AppError::Image(format!(
            "image dimensions {width}x{height} exceed the supported maximum of {MAX_IMAGE_DIMENSION}px per side"
        )));
    }
    let pixels = u64::from(width) * u64::from(height);
    if pixels > MAX_IMAGE_PIXELS {
        return Err(AppError::Image(format!(
            "image is too large: {width}x{height} exceeds {MAX_IMAGE_PIXELS} pixels"
        )));
    }
    Ok(())
}

/// Detect the format from file content (not the extension) and validate the
/// header dimensions before any full decode or staged copy.
pub fn detect_format_and_dimensions(path: &Path) -> Result<(FormatInfo, u32, u32)> {
    let mut reader = ImageReader::open(path)
        .map_err(|err| AppError::Image(format!("cannot open image: {err}")))?
        .with_guessed_format()
        .map_err(|err| AppError::Image(format!("cannot read image header: {err}")))?;
    let format = reader
        .format()
        .ok_or_else(|| AppError::Image("unrecognised image format".to_string()))?;
    let info = format_info(format)?;
    reader.limits(decode_limits());
    let (width, height) = reader
        .into_dimensions()
        .map_err(|err| AppError::Image(format!("invalid or unsupported image: {err}")))?;
    validate_dimensions(width, height)?;
    Ok((info, width, height))
}

fn read_exif_raw(path: &Path) -> Option<Exif> {
    let file = File::open(path).ok()?;
    let mut reader = BufReader::new(file);
    ExifReader::new().read_from_container(&mut reader).ok()
}

fn orientation_from_exif(exif: &Exif) -> Option<Orientation> {
    let field = exif.get_field(Tag::Orientation, In::PRIMARY)?;
    let value = field.value.get_uint(0)?;
    u8::try_from(value)
        .ok()
        .and_then(Orientation::from_exif)
}

fn exif_to_json(exif: &Exif) -> Option<String> {
    let mut map = Map::new();
    for field in exif.fields().take(MAX_EXIF_FIELDS) {
        let base = field.tag.to_string();
        let mut key = base.clone();
        let mut suffix = 1usize;
        while map.contains_key(&key) {
            suffix += 1;
            key = format!("{base} #{suffix}");
        }
        let mut text = field.display_value().with_unit(exif).to_string();
        // ASCII EXIF values are rendered with surrounding quotes; store the
        // readable text without them.
        if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
            text = text[1..text.len() - 1].to_string();
        }
        if text.chars().count() > MAX_EXIF_VALUE_CHARS {
            text = text.chars().take(MAX_EXIF_VALUE_CHARS).collect::<String>() + "…";
        }
        map.insert(key, Value::String(text));
    }
    if map.is_empty() {
        None
    } else {
        serde_json::to_string(&Value::Object(map)).ok()
    }
}

/// Header-only orientation read through the image decoder, used as a fallback
/// when the EXIF container reader does not provide one.
fn decoder_orientation(path: &Path) -> Orientation {
    let Ok(mut reader) = ImageReader::open(path).and_then(|reader| reader.with_guessed_format()) else {
        return Orientation::NoTransforms;
    };
    reader.limits(decode_limits());
    let Ok(mut decoder) = reader.into_decoder() else {
        return Orientation::NoTransforms;
    };
    decoder.orientation().unwrap_or(Orientation::NoTransforms)
}

#[derive(Debug, Clone)]
pub struct ExifInfo {
    pub orientation: Orientation,
    pub json: Option<String>,
}

/// Read available EXIF fields and the display orientation. Missing or
/// malformed EXIF never fails the import.
pub fn read_exif(path: &Path) -> ExifInfo {
    match read_exif_raw(path) {
        Some(exif) => {
            let orientation = orientation_from_exif(&exif)
                .unwrap_or_else(|| decoder_orientation(path));
            let json = exif_to_json(&exif);
            ExifInfo { orientation, json }
        }
        None => ExifInfo {
            orientation: decoder_orientation(path),
            json: None,
        },
    }
}

/// Decode the image with safety limits and apply EXIF orientation so returned
/// dimensions and pixels match the display orientation. The original file is
/// read-only and never modified.
pub fn decode_oriented(path: &Path, orientation: Orientation) -> Result<DynamicImage> {
    let mut reader = ImageReader::open(path)
        .map_err(|err| AppError::Image(format!("cannot open image: {err}")))?
        .with_guessed_format()
        .map_err(|err| AppError::Image(format!("cannot read image header: {err}")))?;
    reader.limits(decode_limits());
    let mut image = reader
        .decode()
        .map_err(|err| AppError::Image(format!("failed to decode image: {err}")))?;
    validate_dimensions(image.width(), image.height())?;
    image.apply_orientation(orientation);
    Ok(image)
}
