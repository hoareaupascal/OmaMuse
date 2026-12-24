use std::path::Path;
use std::sync::Arc;

use crate::database::Database;
use crate::error::Result;
use crate::storage::{LocalStorageProvider, StorageProvider};

/// Shared application state managed by Tauri.
pub struct AppState {
    pub db: Arc<Database>,
    pub storage: Arc<dyn StorageProvider>,
}

impl AppState {
    /// Prepare the managed storage layout and open/migrate the SQLite database
    /// in the Tauri application data directory.
    pub fn initialize(app_data_dir: &Path) -> Result<Self> {
        let storage: Arc<dyn StorageProvider> = Arc::new(LocalStorageProvider::new(app_data_dir));
        storage.ensure_layout()?;
        // Remove stale staged imports left behind by an interrupted operation.
        storage.cleanup_temp()?;
        let db_path = storage.database_dir().join("omamuse.db");
        let db = Arc::new(Database::open(&db_path)?);
        Ok(Self { db, storage })
    }
}
