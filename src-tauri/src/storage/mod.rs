pub mod local_storage;

pub use local_storage::LocalStorageProvider;

use std::path::{Path, PathBuf};

use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivativeKind {
    Thumbnail,
    Preview,
}

impl DerivativeKind {
    pub const fn dir_name(self) -> &'static str {
        match self {
            DerivativeKind::Thumbnail => "thumbnails",
            DerivativeKind::Preview => "previews",
        }
    }

    pub const fn extension(self) -> &'static str {
        "webp"
    }
}

/// An original copied into managed temporary storage, waiting to be committed
/// to the library after processing succeeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedOriginal {
    pub(crate) image_id: String,
    pub(crate) extension: String,
    pub(crate) path: PathBuf,
    pub(crate) storage_key: String,
}

impl StagedOriginal {
    pub fn image_id(&self) -> &str {
        &self.image_id
    }

    pub fn extension(&self) -> &str {
        &self.extension
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn storage_key(&self) -> &str {
        &self.storage_key
    }
}

/// Lightweight storage abstraction. V1 implements only local managed storage;
/// future remote providers can implement the same surface while the database
/// keeps relative storage keys and stable image IDs.
pub trait StorageProvider: Send + Sync {
    fn ensure_layout(&self) -> Result<()>;

    fn database_dir(&self) -> PathBuf;

    fn cache_dir(&self) -> PathBuf;

    fn tmp_dir(&self) -> PathBuf;

    /// Copy an imported source file into the managed staging area without
    /// modifying the source. The final library location is reserved but not
    /// written until `commit_staged_original`.
    fn stage_original(
        &self,
        source: &Path,
        image_id: &str,
        extension: &str,
    ) -> Result<StagedOriginal>;

    /// Atomically move a staged original to its final library path and return
    /// its relative storage key. Refuses to overwrite an existing original.
    fn commit_staged_original(&self, staged: &StagedOriginal) -> Result<String>;

    /// Remove a staged original if processing failed.
    fn discard_staged_original(&self, staged: &StagedOriginal) -> Result<()>;

    /// Validate a relative storage key and resolve it inside the managed root.
    fn resolve_key(&self, storage_key: &str) -> Result<PathBuf>;

    /// Atomically store a thumbnail or preview derivative and return its key.
    fn store_derivative(
        &self,
        image_id: &str,
        kind: DerivativeKind,
        data: &[u8],
    ) -> Result<String>;

    /// Resolve an existing derivative path, or `None` when it is missing.
    fn resolve_derivative(&self, image_id: &str, kind: DerivativeKind) -> Result<Option<PathBuf>>;

    /// Delete a managed file by relative key. Returns `false` if missing.
    fn delete_key(&self, storage_key: &str) -> Result<bool>;

    fn key_exists(&self, storage_key: &str) -> Result<bool>;

    /// Remove leftover files from the staging directory.
    fn cleanup_temp(&self) -> Result<usize>;
}
