use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::{DerivativeKind, StagedOriginal, StorageProvider};
use crate::error::{AppError, Result};

/// Local storage rooted at the Tauri application data directory:
///
/// ```text
/// <root>/
/// ├── database/
/// ├── library/images/
/// ├── thumbnails/
/// ├── previews/
/// ├── cache/
/// └── tmp/
/// ```
#[derive(Debug, Clone)]
pub struct LocalStorageProvider {
    root: PathBuf,
}

impl LocalStorageProvider {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn images_dir(&self) -> PathBuf {
        self.root.join("library").join("images")
    }

    fn thumbnails_dir(&self) -> PathBuf {
        self.root.join("thumbnails")
    }

    fn previews_dir(&self) -> PathBuf {
        self.root.join("previews")
    }

    fn tmp_dir_path(&self) -> PathBuf {
        self.root.join("tmp")
    }

    fn validate_image_id(image_id: &str) -> Result<()> {
        Uuid::parse_str(image_id)
            .map(|_| ())
            .map_err(|_| AppError::InvalidInput(format!("invalid image id: {image_id}")))
    }

    fn validate_extension(extension: &str) -> Result<String> {
        let extension = extension.trim().trim_start_matches('.').to_ascii_lowercase();
        let valid = !extension.is_empty()
            && extension.len() <= 10
            && extension.chars().all(|c| c.is_ascii_alphanumeric());
        if !valid {
            return Err(AppError::InvalidInput(format!(
                "invalid image extension: {extension}"
            )));
        }
        Ok(extension)
    }

    fn original_key(image_id: &str, extension: &str) -> Result<String> {
        Self::validate_image_id(image_id)?;
        let extension = Self::validate_extension(extension)?;
        Ok(format!("images/{image_id}.{extension}"))
    }

    fn derivative_key(image_id: &str, kind: DerivativeKind) -> Result<String> {
        Self::validate_image_id(image_id)?;
        Ok(format!("{}/{image_id}.{}", kind.dir_name(), kind.extension()))
    }

    /// Validate a storage key as `<namespace>/<filename>` where the namespace
    /// is one of the managed asset directories. Raw segment checks reject
    /// empty, `.` and `..` segments before any path normalization can hide them.
    fn validate_key(storage_key: &str) -> Result<(&str, &str)> {
        if storage_key.is_empty() || storage_key.contains(['\0', '\\']) {
            return Err(AppError::InvalidInput(
                "storage key must not be empty".to_string(),
            ));
        }
        let mut segments = storage_key.split('/');
        let prefix = segments.next().unwrap_or("");
        let filename = segments.next().unwrap_or("");
        let extra = segments.next();
        let prefix_valid = matches!(prefix, "images" | "thumbnails" | "previews");
        let filename_valid = !filename.is_empty()
            && filename != "."
            && filename != ".."
            && !filename.chars().any(char::is_control);
        if !prefix_valid || !filename_valid || extra.is_some() {
            return Err(AppError::InvalidInput(format!(
                "invalid storage key: {storage_key}"
            )));
        }
        Ok((prefix, filename))
    }

    /// Physical path relative to the storage root. Database keys keep the
    /// documented `images/<file>` form while originals live under
    /// `library/images/`; derivatives live directly under `thumbnails/` and
    /// `previews/`.
    fn physical_relative(prefix: &str, filename: &str) -> PathBuf {
        if prefix == "images" {
            Path::new("library").join("images").join(filename)
        } else {
            Path::new(prefix).join(filename)
        }
    }

    /// Resolve a relative key inside the managed root, rejecting absolute
    /// paths, `..` traversal, symlink targets and any existing parent that
    /// resolves outside the root.
    fn safe_resolve(&self, storage_key: &str) -> Result<PathBuf> {
        let (prefix, filename) = Self::validate_key(storage_key)?;
        let physical = Self::physical_relative(prefix, filename);
        let full = self.root.join(physical);
        let canonical_root = fs::canonicalize(&self.root).map_err(|err| {
            AppError::Storage(format!("storage root is unavailable: {err}"))
        })?;

        match fs::symlink_metadata(&full) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(AppError::Storage(format!(
                        "storage key refers to a symlink: {storage_key}"
                    )));
                }
                let canonical_full = fs::canonicalize(&full).map_err(|err| {
                    AppError::Storage(format!("cannot resolve storage key {storage_key}: {err}"))
                })?;
                if !canonical_full.starts_with(&canonical_root) {
                    return Err(AppError::Storage(format!(
                        "storage key escapes managed root: {storage_key}"
                    )));
                }
            }
            Err(err) if err.kind() == ErrorKind::NotFound => {
                // For new targets, check the nearest existing ancestor so a
                // symlinked directory cannot redirect writes outside the root.
                let mut parent = full.parent();
                while let Some(candidate) = parent {
                    match fs::symlink_metadata(candidate) {
                        Ok(_) => {
                            let canonical_parent = fs::canonicalize(candidate).map_err(|err| {
                                AppError::Storage(format!(
                                    "cannot resolve storage path for {storage_key}: {err}"
                                ))
                            })?;
                            if !canonical_parent.starts_with(&canonical_root) {
                                return Err(AppError::Storage(format!(
                                    "storage key escapes managed root: {storage_key}"
                                )));
                            }
                            break;
                        }
                        Err(ancestor_err) if ancestor_err.kind() == ErrorKind::NotFound => {
                            parent = candidate.parent();
                        }
                        Err(ancestor_err) => {
                            return Err(AppError::Storage(format!(
                                "cannot inspect storage path for {storage_key}: {ancestor_err}"
                            )));
                        }
                    }
                }
            }
            Err(err) => {
                return Err(AppError::Storage(format!(
                    "cannot inspect storage key {storage_key}: {err}"
                )));
            }
        }

        Ok(full)
    }

    fn write_atomic(target: &Path, data: &[u8]) -> Result<()> {
        let parent = target.parent().ok_or_else(|| {
            AppError::Storage(format!("invalid target path: {}", target.display()))
        })?;
        fs::create_dir_all(parent).map_err(|err| {
            AppError::Storage(format!("cannot create {}: {err}", parent.display()))
        })?;
        let file_name = target
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("file");
        let temp = parent.join(format!(".{file_name}.{}.tmp", Uuid::new_v4()));
        if let Err(err) = fs::write(&temp, data) {
            let _ = fs::remove_file(&temp);
            return Err(AppError::Storage(format!(
                "cannot write {}: {err}",
                target.display()
            )));
        }
        if let Err(err) = fs::rename(&temp, target) {
            let _ = fs::remove_file(&temp);
            return Err(AppError::Storage(format!(
                "cannot commit {}: {err}",
                target.display()
            )));
        }
        Ok(())
    }

    fn ensure_staged_in_tmp(&self, staged: &StagedOriginal) -> Result<()> {
        let tmp = self.tmp_dir_path();
        if staged.path.parent() != Some(tmp.as_path()) {
            return Err(AppError::InvalidInput(
                "staged file is not inside the managed temporary directory".to_string(),
            ));
        }
        Ok(())
    }
}

impl StorageProvider for LocalStorageProvider {
    fn ensure_layout(&self) -> Result<()> {
        let directories = [
            self.root.clone(),
            self.database_dir(),
            self.images_dir(),
            self.thumbnails_dir(),
            self.previews_dir(),
            self.cache_dir(),
            self.tmp_dir_path(),
        ];
        for directory in directories {
            fs::create_dir_all(&directory).map_err(|err| {
                AppError::Storage(format!(
                    "failed to create storage directory {}: {err}",
                    directory.display()
                ))
            })?;
        }
        Ok(())
    }

    fn database_dir(&self) -> PathBuf {
        self.root.join("database")
    }

    fn cache_dir(&self) -> PathBuf {
        self.root.join("cache")
    }

    fn tmp_dir(&self) -> PathBuf {
        self.tmp_dir_path()
    }

    fn stage_original(
        &self,
        source: &Path,
        image_id: &str,
        extension: &str,
    ) -> Result<StagedOriginal> {
        self.ensure_layout()?;
        Self::validate_image_id(image_id)?;
        let extension = Self::validate_extension(extension)?;
        let metadata = fs::metadata(source).map_err(|err| {
            AppError::Storage(format!(
                "source image is unavailable ({}): {err}",
                source.display()
            ))
        })?;
        if !metadata.is_file() {
            return Err(AppError::InvalidInput(format!(
                "source is not a regular file: {}",
                source.display()
            )));
        }

        let storage_key = Self::original_key(image_id, &extension)?;
        let final_path = self.safe_resolve(&storage_key)?;
        if final_path.exists() {
            return Err(AppError::Conflict(format!(
                "an original already exists for image {image_id}"
            )));
        }

        let staged_path = self
            .tmp_dir_path()
            .join(format!("{image_id}.{extension}.{}.staged", Uuid::new_v4()));
        if let Err(err) = fs::copy(source, &staged_path) {
            let _ = fs::remove_file(&staged_path);
            return Err(AppError::Storage(format!(
                "failed to stage {}: {err}",
                source.display()
            )));
        }

        Ok(StagedOriginal {
            image_id: image_id.to_string(),
            extension,
            path: staged_path,
            storage_key,
        })
    }

    fn commit_staged_original(&self, staged: &StagedOriginal) -> Result<String> {
        self.ensure_layout()?;
        self.ensure_staged_in_tmp(staged)?;
        let final_path = self.safe_resolve(&staged.storage_key)?;
        if final_path.exists() {
            return Err(AppError::Conflict(format!(
                "an original already exists at {}",
                staged.storage_key
            )));
        }
        match fs::symlink_metadata(&staged.path) {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => {
                return Err(AppError::Storage(
                    "staged original is not a regular file".to_string(),
                ));
            }
            Err(err) if err.kind() == ErrorKind::NotFound => {
                return Err(AppError::NotFound(format!(
                    "staged original {}",
                    staged.path.display()
                )));
            }
            Err(err) => {
                return Err(AppError::Storage(format!(
                    "cannot inspect staged original: {err}"
                )));
            }
        }
        fs::rename(&staged.path, &final_path).map_err(|err| {
            AppError::Storage(format!(
                "failed to commit original {}: {err}",
                staged.storage_key
            ))
        })?;
        Ok(staged.storage_key.clone())
    }

    fn discard_staged_original(&self, staged: &StagedOriginal) -> Result<()> {
        self.ensure_staged_in_tmp(staged)?;
        match fs::remove_file(&staged.path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(AppError::Storage(format!(
                "failed to discard staged file: {err}"
            ))),
        }
    }

    fn resolve_key(&self, storage_key: &str) -> Result<PathBuf> {
        self.ensure_layout()?;
        self.safe_resolve(storage_key)
    }

    fn store_derivative(
        &self,
        image_id: &str,
        kind: DerivativeKind,
        data: &[u8],
    ) -> Result<String> {
        self.ensure_layout()?;
        let key = Self::derivative_key(image_id, kind)?;
        let target = self.safe_resolve(&key)?;
        Self::write_atomic(&target, data)?;
        Ok(key)
    }

    fn resolve_derivative(&self, image_id: &str, kind: DerivativeKind) -> Result<Option<PathBuf>> {
        self.ensure_layout()?;
        let key = Self::derivative_key(image_id, kind)?;
        let target = self.safe_resolve(&key)?;
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.is_file() => Ok(Some(target)),
            Ok(_) => Ok(None),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
            Err(err) => Err(AppError::Storage(format!(
                "cannot inspect derivative {key}: {err}"
            ))),
        }
    }

    fn delete_key(&self, storage_key: &str) -> Result<bool> {
        self.ensure_layout()?;
        let target = self.safe_resolve(storage_key)?;
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.is_file() => {
                fs::remove_file(&target).map_err(|err| {
                    AppError::Storage(format!("failed to delete {storage_key}: {err}"))
                })?;
                Ok(true)
            }
            Ok(_) => Err(AppError::Storage(format!(
                "refusing to delete non-regular file: {storage_key}"
            ))),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
            Err(err) => Err(AppError::Storage(format!(
                "cannot inspect storage key {storage_key}: {err}"
            ))),
        }
    }

    fn key_exists(&self, storage_key: &str) -> Result<bool> {
        self.ensure_layout()?;
        let target = self.safe_resolve(storage_key)?;
        match fs::symlink_metadata(&target) {
            Ok(meta) => Ok(meta.is_file()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
            Err(err) => Err(AppError::Storage(format!(
                "cannot inspect storage key {storage_key}: {err}"
            ))),
        }
    }

    fn cleanup_temp(&self) -> Result<usize> {
        self.ensure_layout()?;
        let tmp = self.tmp_dir_path();
        let mut removed = 0usize;
        let entries = fs::read_dir(&tmp).map_err(|err| {
            AppError::Storage(format!("failed to read {}: {err}", tmp.display()))
        })?;
        for entry in entries {
            let entry = entry.map_err(|err| {
                AppError::Storage(format!("failed to read temp entry: {err}"))
            })?;
            let path = entry.path();
            match fs::symlink_metadata(&path) {
                Ok(meta) if meta.is_file() || meta.file_type().is_symlink() => {
                    match fs::remove_file(&path) {
                        Ok(()) => removed += 1,
                        Err(err) if err.kind() == ErrorKind::NotFound => {}
                        Err(err) => {
                            return Err(AppError::Storage(format!(
                                "failed to clean temp file {}: {err}",
                                path.display()
                            )));
                        }
                    }
                }
                Ok(_) => {}
                Err(err) if err.kind() == ErrorKind::NotFound => {}
                Err(err) => {
                    return Err(AppError::Storage(format!(
                        "failed to inspect temp entry {}: {err}",
                        path.display()
                    )));
                }
            }
        }
        Ok(removed)
    }
}
