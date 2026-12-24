use std::collections::{BTreeMap, BTreeSet};

use image::imageops::FilterType;
use image::{DynamicImage, RgbaImage};

use crate::models::Tone;

pub const MAX_PALETTE_COLORS: usize = 16;
const SAMPLE_MAX_EDGE: u32 = 128;

// Tone thresholds (relative luma in 0..255, Rec. 709 coefficients).
const DARK_LUMA_THRESHOLD: f64 = 51.0;
const LIGHT_LUMA_THRESHOLD: f64 = 204.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteExtraction {
    pub colors: Vec<String>,
    pub tone: Tone,
}

#[derive(Debug, Clone)]
struct Bucket {
    key: (u8, u8, u8),
    count: u64,
    r_sum: u64,
    g_sum: u64,
    b_sum: u64,
}

impl Bucket {
    fn new(key: (u8, u8, u8)) -> Self {
        Self {
            key,
            count: 0,
            r_sum: 0,
            g_sum: 0,
            b_sum: 0,
        }
    }
}

#[derive(Debug, Clone, Default)]
struct ToneStats {
    count: u64,
    dark: u64,
    light: u64,
    luma_sum: f64,
}

fn sample_image(image: &DynamicImage) -> RgbaImage {
    let (width, height) = (image.width(), image.height());
    let longest = width.max(height);
    if longest == 0 || longest <= SAMPLE_MAX_EDGE {
        return image.to_rgba8();
    }
    let scale = SAMPLE_MAX_EDGE as f64 / longest as f64;
    let new_width = ((width as f64) * scale).round().max(1.0) as u32;
    let new_height = ((height as f64) * scale).round().max(1.0) as u32;
    image
        .resize(new_width, new_height, FilterType::Triangle)
        .to_rgba8()
}

fn tone_from_stats(stats: &ToneStats) -> Tone {
    if stats.count == 0 {
        return Tone::Unknown;
    }
    let total = stats.count as f64;
    let dark_fraction = stats.dark as f64 / total;
    let light_fraction = stats.light as f64 / total;
    let mean_luma = stats.luma_sum / total;

    if dark_fraction >= 0.55 {
        Tone::Dark
    } else if light_fraction >= 0.55 {
        Tone::Light
    } else if dark_fraction >= 0.15 && light_fraction >= 0.15 {
        Tone::Mixed
    } else if mean_luma < 102.0 {
        Tone::Dark
    } else if mean_luma > 153.0 {
        Tone::Light
    } else {
        Tone::Mixed
    }
}

#[derive(Debug, Clone)]
struct ColorBox {
    entries: Vec<Bucket>,
}

impl ColorBox {
    fn count(&self) -> u64 {
        self.entries.iter().map(|entry| entry.count).sum()
    }

    fn channel_range(&self, channel: usize) -> u8 {
        let mut min = u8::MAX;
        let mut max = u8::MIN;
        for entry in &self.entries {
            let value = match channel {
                0 => entry.key.0,
                1 => entry.key.1,
                _ => entry.key.2,
            };
            min = min.min(value);
            max = max.max(value);
        }
        if self.entries.is_empty() {
            0
        } else {
            max - min
        }
    }

    fn ranges(&self) -> [u8; 3] {
        [
            self.channel_range(0),
            self.channel_range(1),
            self.channel_range(2),
        ]
    }

    fn max_range(&self) -> u8 {
        *self.ranges().iter().max().unwrap_or(&0)
    }

    fn split_channel(&self) -> usize {
        let [r, g, b] = self.ranges();
        if r >= g && r >= b {
            0
        } else if g >= b {
            1
        } else {
            2
        }
    }

    fn split_at_weighted_median(&mut self, channel: usize) -> Option<ColorBox> {
        if self.entries.len() < 2 {
            return None;
        }
        let channel_value = |bucket: &Bucket| match channel {
            0 => bucket.key.0,
            1 => bucket.key.1,
            _ => bucket.key.2,
        };
        self.entries.sort_by(|a, b| {
            channel_value(a)
                .cmp(&channel_value(b))
                .then_with(|| a.key.cmp(&b.key))
        });

        let total: u64 = self.count();
        let half = (total + 1) / 2;
        let mut cumulative = 0u64;
        let mut split_index = 1usize;
        for (index, entry) in self.entries.iter().enumerate() {
            cumulative += entry.count;
            if cumulative >= half {
                split_index = index + 1;
                break;
            }
        }
        let split_index = split_index.clamp(1, self.entries.len() - 1);
        let right = self.entries.split_off(split_index);
        Some(ColorBox { entries: right })
    }

    fn average(&self) -> (u64, (u8, u8, u8), String) {
        let count: u64 = self.entries.iter().map(|entry| entry.count).sum();
        let r_sum: u64 = self.entries.iter().map(|entry| entry.r_sum).sum();
        let g_sum: u64 = self.entries.iter().map(|entry| entry.g_sum).sum();
        let b_sum: u64 = self.entries.iter().map(|entry| entry.b_sum).sum();
        let half = count / 2;
        let average = (
            ((r_sum + half) / count) as u8,
            ((g_sum + half) / count) as u8,
            ((b_sum + half) / count) as u8,
        );
        let hex = format!("#{:02x}{:02x}{:02x}", average.0, average.1, average.2);
        (count, average, hex)
    }
}

fn median_cut_palette(entries: Vec<Bucket>) -> Vec<String> {
    if entries.is_empty() {
        return Vec::new();
    }
    let mut boxes: Vec<ColorBox> = entries
        .into_iter()
        .map(|entry| ColorBox {
            entries: vec![entry],
        })
        .collect();

    while boxes.len() < MAX_PALETTE_COLORS {
        let mut best_index: Option<usize> = None;
        let mut best_range = 0u8;
        let mut best_count = 0u64;
        for (index, color_box) in boxes.iter().enumerate() {
            if color_box.entries.len() < 2 {
                continue;
            }
            let range = color_box.max_range();
            if range == 0 {
                continue;
            }
            let count = color_box.count();
            let is_better = match best_index {
                None => true,
                Some(_) => range > best_range || (range == best_range && count > best_count),
            };
            if is_better {
                best_index = Some(index);
                best_range = range;
                best_count = count;
            }
        }
        let Some(index) = best_index else {
            break;
        };
        let channel = boxes[index].split_channel();
        let Some(right) = boxes[index].split_at_weighted_median(channel) else {
            break;
        };
        boxes.push(right);
    }

    let mut ranked: Vec<(u64, (u8, u8, u8), String)> = boxes
        .iter()
        .map(|color_box| color_box.average())
        .collect();
    // Dominant color first (largest pixel share), then deterministic tie-breaks.
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });

    let mut seen = BTreeSet::new();
    let mut colors = Vec::new();
    for (_, average, hex) in ranked {
        if seen.insert(average) {
            colors.push(hex);
            if colors.len() == MAX_PALETTE_COLORS {
                break;
            }
        }
    }
    colors
}

/// Extract a deterministic palette and tone from a display-oriented image.
///
/// Pixels are sampled on a copy downscaled to at most 128px on the longest
/// edge (smaller images are used as-is). Fully transparent pixels are excluded.
/// Colors are grouped into 5-bit RGB buckets, median-cut into at most 16 boxes,
/// averaged, deduplicated and ordered by pixel share (dominant first). Fully
/// transparent images yield an empty palette and `Tone::Unknown`.
pub fn extract_palette(image: &DynamicImage) -> PaletteExtraction {
    let sample = sample_image(image);
    let mut buckets: BTreeMap<(u8, u8, u8), Bucket> = BTreeMap::new();
    let mut stats = ToneStats::default();

    for pixel in sample.pixels() {
        let [r, g, b, a] = pixel.0;
        if a == 0 {
            continue;
        }
        let key = (r >> 3, g >> 3, b >> 3);
        let bucket = buckets.entry(key).or_insert_with(|| Bucket::new(key));
        bucket.count += 1;
        bucket.r_sum += u64::from(r);
        bucket.g_sum += u64::from(g);
        bucket.b_sum += u64::from(b);

        let luma =
            0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b);
        stats.count += 1;
        stats.luma_sum += luma;
        if luma < DARK_LUMA_THRESHOLD {
            stats.dark += 1;
        } else if luma > LIGHT_LUMA_THRESHOLD {
            stats.light += 1;
        }
    }

    let tone = tone_from_stats(&stats);
    let entries: Vec<Bucket> = buckets.into_values().collect();
    let colors = median_cut_palette(entries);

    PaletteExtraction { colors, tone }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn rgba_image(width: u32, height: u32, pixels: &[[u8; 4]]) -> DynamicImage {
        let mut buffer = RgbaImage::new(width, height);
        for (index, pixel) in pixels.iter().enumerate() {
            let x = (index as u32) % width;
            let y = (index as u32) / width;
            buffer.put_pixel(x, y, Rgba(*pixel));
        }
        DynamicImage::ImageRgba8(buffer)
    }

    #[test]
    fn flat_color_yields_one_color() {
        let image = rgba_image(4, 4, &[[12, 34, 56, 255]; 16]);
        let result = extract_palette(&image);
        assert_eq!(result.colors, vec!["#0c2238"]);
        assert_eq!(result.tone, Tone::Dark);
    }

    #[test]
    fn transparent_pixels_are_excluded() {
        let mut pixels = vec![[0, 0, 0, 0]; 8];
        pixels.extend(vec![[255, 255, 255, 255]; 8]);
        let image = rgba_image(4, 4, &pixels);
        let result = extract_palette(&image);
        assert_eq!(result.colors, vec!["#ffffff"]);
        assert_eq!(result.tone, Tone::Light);
    }

    #[test]
    fn fully_transparent_image_is_unknown_with_empty_palette() {
        let image = rgba_image(2, 2, &[[0, 0, 0, 0]; 4]);
        let result = extract_palette(&image);
        assert!(result.colors.is_empty());
        assert_eq!(result.tone, Tone::Unknown);
    }

    #[test]
    fn black_and_white_is_mixed_with_deterministic_order() {
        let mut pixels = vec![[0, 0, 0, 255]; 8];
        pixels.extend(vec![[255, 255, 255, 255]; 8]);
        let image = rgba_image(4, 4, &pixels);
        let result = extract_palette(&image);
        assert_eq!(result.colors, vec!["#000000", "#ffffff"]);
        assert_eq!(result.tone, Tone::Mixed);
        assert_eq!(extract_palette(&image), result);
    }

    #[test]
    fn many_colors_are_bounded_to_sixteen_and_deterministic() {
        let mut pixels = Vec::new();
        for i in 0..64u32 {
            pixels.push([
                ((i % 8) * 32) as u8,
                ((i / 8) * 32) as u8,
                ((i * 4) % 256) as u8,
                255,
            ]);
        }
        let image = rgba_image(8, 8, &pixels);
        let first = extract_palette(&image);
        let second = extract_palette(&image);
        assert_eq!(first, second);
        assert_eq!(first.colors.len(), 16);
        let unique: BTreeSet<&String> = first.colors.iter().collect();
        assert_eq!(unique.len(), 16);
        assert!(first.colors.iter().all(|color| {
            color.len() == 7
                && color.starts_with('#')
                && color[1..].chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        }));
    }

    #[test]
    fn mid_gray_is_mixed_tone() {
        let image = rgba_image(2, 2, &[[128, 128, 128, 255]; 4]);
        let result = extract_palette(&image);
        assert_eq!(result.colors, vec!["#808080"]);
        assert_eq!(result.tone, Tone::Mixed);
    }
}
