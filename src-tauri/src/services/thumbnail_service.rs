use image::imageops::FilterType;
use image::DynamicImage;

use crate::error::{AppError, Result};

pub const THUMBNAIL_MAX_EDGE: u32 = 512;
pub const PREVIEW_MAX_EDGE: u32 = 2048;
const THUMBNAIL_QUALITY: f32 = 80.0;
const PREVIEW_QUALITY: f32 = 84.0;

pub struct Derivatives {
    pub thumbnail: Vec<u8>,
    pub preview: Vec<u8>,
}

/// Resize preserving aspect ratio so the longest edge is at most `max_edge`.
/// Images already within the limit are returned unchanged (never upscaled).
pub fn resize_to_max(image: &DynamicImage, max_edge: u32) -> DynamicImage {
    let (width, height) = (image.width(), image.height());
    let longest = width.max(height);
    if longest == 0 || longest <= max_edge {
        return image.clone();
    }
    let scale = max_edge as f64 / longest as f64;
    let new_width = ((width as f64) * scale).round().max(1.0) as u32;
    let new_height = ((height as f64) * scale).round().max(1.0) as u32;
    image.resize(new_width, new_height, FilterType::CatmullRom)
}

/// Encode as lossy WebP through libwebp (the `webp` crate). Alpha is preserved
/// for images with transparency; RGB is used otherwise to avoid an alpha channel.
pub fn encode_webp(image: &DynamicImage, quality: f32) -> Result<Vec<u8>> {
    if image.color().has_alpha() {
        let rgba = image.to_rgba8();
        let memory = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height())
            .encode_simple(false, quality)
            .map_err(|err| AppError::Image(format!("WebP encoding failed: {err:?}")))?;
        Ok(memory.to_vec())
    } else {
        let rgb = image.to_rgb8();
        let memory = webp::Encoder::from_rgb(rgb.as_raw(), rgb.width(), rgb.height())
            .encode_simple(false, quality)
            .map_err(|err| AppError::Image(format!("WebP encoding failed: {err:?}")))?;
        Ok(memory.to_vec())
    }
}

/// Generate the gallery thumbnail and viewer preview derivatives as WebP bytes.
pub fn generate_derivatives(image: &DynamicImage) -> Result<Derivatives> {
    let preview_image = resize_to_max(image, PREVIEW_MAX_EDGE);
    let thumbnail_image = resize_to_max(&preview_image, THUMBNAIL_MAX_EDGE);
    let preview = encode_webp(&preview_image, PREVIEW_QUALITY)?;
    let thumbnail = encode_webp(&thumbnail_image, THUMBNAIL_QUALITY)?;
    Ok(Derivatives {
        thumbnail,
        preview,
    })
}
