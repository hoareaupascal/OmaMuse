pub mod images;
pub mod library;
pub mod sets;

use crate::error::{AppError, Result};

pub(crate) async fn run_blocking<T, F>(label: &'static str, task: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|err| AppError::State(format!("{label} task failed: {err}")))?
}
