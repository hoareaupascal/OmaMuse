use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Dark,
    Light,
    Mixed,
    Unknown,
}

impl Tone {
    pub const fn as_str(self) -> &'static str {
        match self {
            Tone::Dark => "dark",
            Tone::Light => "light",
            Tone::Mixed => "mixed",
            Tone::Unknown => "unknown",
        }
    }
}

impl fmt::Display for Tone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Tone {
    type Err = AppError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "dark" => Ok(Tone::Dark),
            "light" => Ok(Tone::Light),
            "mixed" => Ok(Tone::Mixed),
            "unknown" => Ok(Tone::Unknown),
            other => Err(AppError::InvalidInput(format!("invalid tone value: {other}"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: String,
    pub collection_id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderDeleteSummary {
    pub moved_images: u64,
    pub reparented_folders: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Image {
    pub id: String,
    pub collection_id: String,
    pub folder_id: Option<String>,
    pub filename: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub storage_key: String,
    pub content_hash: String,
    pub mime_type: String,
    pub format: String,
    pub file_size: i64,
    pub width: i64,
    pub height: i64,
    pub aspect_ratio: f64,
    pub is_favorite: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewImage {
    pub collection_id: String,
    pub folder_id: Option<String>,
    pub filename: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub storage_key: String,
    pub content_hash: String,
    pub mime_type: String,
    pub format: String,
    pub file_size: i64,
    pub width: i64,
    pub height: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub name_normalized: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageMetadata {
    pub image_id: String,
    pub tone: Tone,
    pub dominant_color: Option<String>,
    pub visual_theme: Option<String>,
    pub design_scheme: Option<String>,
    pub exif_json: Option<String>,
    pub metadata_updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageMetadataInput {
    pub tone: Tone,
    pub dominant_color: Option<String>,
    pub visual_theme: Option<String>,
    pub design_scheme: Option<String>,
    pub exif_json: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteColor {
    pub image_id: String,
    pub position: i64,
    pub hex_color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    pub value: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportItemStatus {
    Imported,
    Duplicate,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportItemResult {
    pub source_path: String,
    pub filename: String,
    pub status: ImportItemStatus,
    pub image_id: Option<String>,
    pub existing_image_id: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub total: usize,
    pub imported: usize,
    pub duplicates_skipped: usize,
    pub failed: usize,
    #[serde(default)]
    pub set_id: Option<String>,
    pub items: Vec<ImportItemResult>,
}

impl ImportReport {
    pub fn empty() -> Self {
        Self {
            total: 0,
            imported: 0,
            duplicates_skipped: 0,
            failed: 0,
            set_id: None,
            items: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaletteResult {
    pub image_id: String,
    pub colors: Vec<String>,
    pub tone: Tone,
    pub dominant_color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DerivativeResult {
    pub image_id: String,
    pub thumbnail_key: String,
    pub preview_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionSummary {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: i64,
    pub image_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderSummary {
    pub id: String,
    pub collection_id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub sort_order: i64,
    pub image_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GalleryCardKind {
    Image,
    Set,
}

/// One masonry card. A standalone image card has `kind = image`, `id` equal to
/// the image ID and `imageCount = 1`. A multi-image set card has `kind = set`,
/// `id` equal to the set ID and `coverImageId` pointing at its cover image.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryImage {
    pub kind: GalleryCardKind,
    pub id: String,
    pub cover_image_id: String,
    pub image_count: i64,
    pub collection_id: String,
    pub folder_id: Option<String>,
    pub filename: String,
    pub title: Option<String>,
    pub width: i64,
    pub height: i64,
    pub aspect_ratio: f64,
    pub is_favorite: bool,
    pub tone: Tone,
    pub dominant_color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryPage {
    pub items: Vec<GalleryImage>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GalleryScope {
    All,
    Favorites,
    Collection,
    Folder,
}

fn default_gallery_limit() -> i64 {
    60
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum GallerySort {
    #[default]
    Recent,
    Modified,
    Filename,
    Dimensions,
    Size,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GalleryFilters {
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub tone: Option<String>,
    #[serde(default)]
    pub dominant_color: Option<String>,
    #[serde(default)]
    pub visual_theme: Option<String>,
    #[serde(default)]
    pub design_scheme: Option<String>,
    #[serde(default)]
    pub min_long_edge: Option<i64>,
    #[serde(default)]
    pub tag_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryQuery {
    pub scope: GalleryScope,
    #[serde(default)]
    pub collection_id: Option<String>,
    #[serde(default)]
    pub folder_id: Option<String>,
    #[serde(default)]
    pub filters: GalleryFilters,
    #[serde(default)]
    pub sort: GallerySort,
    #[serde(default)]
    pub offset: i64,
    #[serde(default = "default_gallery_limit")]
    pub limit: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagListEntry {
    pub id: String,
    pub name: String,
    pub image_count: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterFacets {
    pub formats: Vec<String>,
    pub tones: Vec<String>,
    pub dominant_colors: Vec<String>,
    pub visual_themes: Vec<String>,
    pub design_schemes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagSummary {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageDetails {
    pub id: String,
    pub collection_id: String,
    pub collection_name: String,
    pub folder_id: Option<String>,
    pub folder_name: Option<String>,
    pub filename: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub storage_key: String,
    pub mime_type: String,
    pub format: String,
    pub file_size: i64,
    pub width: i64,
    pub height: i64,
    pub aspect_ratio: f64,
    pub is_favorite: bool,
    pub tone: Tone,
    pub dominant_color: Option<String>,
    pub visual_theme: Option<String>,
    pub design_scheme: Option<String>,
    pub exif_json: Option<String>,
    pub tags: Vec<TagSummary>,
    pub palette: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateImageDetailsInput {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub visual_theme: Option<String>,
    #[serde(default)]
    pub design_scheme: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageSet {
    pub id: String,
    pub collection_id: String,
    pub folder_id: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub visual_theme: Option<String>,
    pub design_scheme: Option<String>,
    pub is_favorite: bool,
    pub cover_image_id: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewImageSet {
    pub collection_id: String,
    pub folder_id: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub visual_theme: Option<String>,
    pub design_scheme: Option<String>,
    pub cover_image_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageSetDetails {
    pub id: String,
    pub collection_id: String,
    pub collection_name: String,
    pub folder_id: Option<String>,
    pub folder_name: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub visual_theme: Option<String>,
    pub design_scheme: Option<String>,
    pub is_favorite: bool,
    pub cover_image_id: String,
    pub tags: Vec<TagSummary>,
    pub images: Vec<ImageDetails>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateImageSetInput {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub visual_theme: Option<String>,
    #[serde(default)]
    pub design_scheme: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}
