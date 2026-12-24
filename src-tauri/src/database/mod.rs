pub mod migrations;
pub mod repositories;
pub mod validation;

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::error::{AppError, Result};

/// Configure every new connection consistently.
pub fn configure_connection(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 5000;",
    )?;
    Ok(())
}

/// Small SQLite handle shared through Tauri state.
///
/// `rusqlite::Connection` is `Send` but not `Sync`, so access is serialized
/// through a mutex. Callers that need multiple statements to be atomic should
/// use `conn.unchecked_transaction()` or a repository function that does so.
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Open (or create) a database file, configure it and run migrations.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut conn = Connection::open(path)?;
        configure_connection(&conn)?;
        migrations::migrate(&mut conn, Some(path))?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// In-memory database for tests and fixtures.
    pub fn open_in_memory() -> Result<Self> {
        let mut conn = Connection::open_in_memory()?;
        configure_connection(&conn)?;
        migrations::migrate(&mut conn, None)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Run `f` with exclusive access to the connection.
    pub fn with_conn<T>(&self, f: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| AppError::State("database lock poisoned".to_string()))?;
        f(&mut guard)
    }

    pub fn schema_version(&self) -> Result<i64> {
        self.with_conn(|conn| migrations::schema_version(conn))
    }
}
