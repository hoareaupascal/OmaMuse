use serde::ser::{Serialize, Serializer};

/// Application error shared by the database, storage and service layers.
///
/// Tauri commands serialize this as a user-facing string; the frontend treats
/// command rejections as messages rather than structured errors.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(String),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("migration error: {0}")]
    Migration(String),
    #[error("image error: {0}")]
    Image(String),
    #[error("state error: {0}")]
    State(String),
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        match &err {
            rusqlite::Error::SqliteFailure(ffi_err, message) => {
                let detail = message
                    .clone()
                    .unwrap_or_else(|| err.to_string());
                if ffi_err.code == rusqlite::ErrorCode::ConstraintViolation {
                    AppError::Conflict(detail)
                } else {
                    AppError::Database(detail)
                }
            }
            rusqlite::Error::QueryReturnedNoRows => AppError::NotFound("record not found".to_string()),
            _ => AppError::Database(err.to_string()),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
