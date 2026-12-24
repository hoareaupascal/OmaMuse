use std::fs;
use std::io::ErrorKind;

use uuid::Uuid;

use crate::database::repositories::images;
use crate::database::Database;
use crate::error::{AppError, Result};
use crate::storage::{DerivativeKind, StorageProvider};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetVariant {
    Thumbnail,
    Preview,
    Original,
}

impl AssetVariant {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "thumb" | "thumbnail" => Some(AssetVariant::Thumbnail),
            "preview" => Some(AssetVariant::Preview),
            "original" => Some(AssetVariant::Original),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct AssetBytes {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

fn load_derivative(
    storage: &dyn StorageProvider,
    image_id: &str,
    kind: DerivativeKind,
) -> Result<AssetBytes> {
    let Some(path) = storage.resolve_derivative(image_id, kind)? else {
        let label = match kind {
            DerivativeKind::Thumbnail => "thumbnail",
            DerivativeKind::Preview => "preview",
        };
        return Err(AppError::NotFound(format!(
            "{label} derivative for image {image_id}"
        )));
    };
    let bytes = fs::read(&path).map_err(|err| match err.kind() {
        ErrorKind::NotFound => AppError::NotFound(format!(
            "derivative for image {image_id} is missing"
        )),
        _ => AppError::Storage(format!("failed to read derivative: {err}")),
    })?;
    Ok(AssetBytes {
        bytes,
        content_type: "image/webp".to_string(),
    })
}

/// Load a managed asset for the local `omamuse://` protocol. Only validated
/// image IDs and known variants are accepted; paths never come from the URL.
pub fn load_asset(
    db: &Database,
    storage: &dyn StorageProvider,
    image_id: &str,
    variant: AssetVariant,
) -> Result<AssetBytes> {
    Uuid::parse_str(image_id)
        .map_err(|_| AppError::InvalidInput(format!("invalid image id: {image_id}")))?;
    match variant {
        AssetVariant::Thumbnail => load_derivative(storage, image_id, DerivativeKind::Thumbnail),
        AssetVariant::Preview => load_derivative(storage, image_id, DerivativeKind::Preview),
        AssetVariant::Original => {
            let image = db.with_conn(|conn| images::get(conn, image_id))?;
            let path = storage.resolve_key(&image.storage_key)?;
            let bytes = fs::read(&path).map_err(|err| match err.kind() {
                ErrorKind::NotFound => AppError::NotFound(format!(
                    "managed original for image {image_id}"
                )),
                _ => AppError::Storage(format!("failed to read original: {err}")),
            })?;
            Ok(AssetBytes {
                bytes,
                content_type: image.mime_type,
            })
        }
    }
}
