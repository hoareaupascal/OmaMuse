use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

use crate::error::{AppError, Result};

struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "initial_schema",
        sql: include_str!("migrations/0001_initial_schema.sql"),
    },
    Migration {
        version: 2,
        name: "performance_indexes",
        sql: include_str!("migrations/0002_performance_indexes.sql"),
    },
    Migration {
        version: 3,
        name: "image_sets",
        sql: include_str!("migrations/0003_image_sets.sql"),
    },
];

/// Latest schema version known to this build.
pub const LATEST_VERSION: i64 = 3;

pub fn schema_version(conn: &Connection) -> Result<i64> {
    conn.query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(AppError::from)
}

/// Apply pending migrations in order. Before upgrading an existing database
/// (`user_version > 0`) a backup copy is written next to `db_path` when one is
/// supplied. Each migration runs in its own transaction together with its
/// `user_version` bump, so a failed migration leaves the schema untouched.
pub fn migrate(conn: &mut Connection, db_path: Option<&Path>) -> Result<()> {
    migrate_with(conn, MIGRATIONS, db_path)
}

fn migrate_with(conn: &mut Connection, migrations: &[Migration], db_path: Option<&Path>) -> Result<()> {
    let current = schema_version(conn)?;
    let pending: Vec<&Migration> = migrations
        .iter()
        .filter(|migration| migration.version > current)
        .collect();
    if pending.is_empty() {
        return Ok(());
    }

    if current > 0 {
        if let Some(path) = db_path {
            let backup = backup_path(path, current)?;
            backup_database(conn, &backup)?;
        }
    }

    for migration in pending {
        apply_migration(conn, migration)?;
    }
    Ok(())
}

fn apply_migration(conn: &mut Connection, migration: &Migration) -> Result<()> {
    let tx = conn.transaction().map_err(AppError::from)?;
    tx.execute_batch(migration.sql).map_err(|err| {
        AppError::Migration(format!(
            "migration {} ({}) failed: {err}",
            migration.version, migration.name
        ))
    })?;
    tx.pragma_update(None, "user_version", migration.version)
        .map_err(AppError::from)?;
    tx.commit().map_err(AppError::from)?;
    Ok(())
}

fn backup_path(db_path: &Path, version: i64) -> Result<PathBuf> {
    let parent = db_path.parent().unwrap_or_else(|| Path::new("."));
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    Ok(parent.join(format!("omamuse.backup-v{version}-{stamp}.db")))
}

/// Copy the current database to `destination` using SQLite's consistent
/// `VACUUM INTO` snapshot. Refuses to overwrite an existing backup file.
pub fn backup_database(conn: &Connection, destination: &Path) -> Result<()> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    if destination.exists() {
        return Err(AppError::Migration(format!(
            "backup destination already exists: {}",
            destination.display()
        )));
    }
    let destination = destination.to_str().ok_or_else(|| {
        AppError::Migration("backup path is not valid UTF-8".to_string())
    })?;
    let mut statement = conn
        .prepare("VACUUM INTO ?1")
        .map_err(|err| AppError::Migration(format!("prepare backup failed: {err}")))?;
    statement
        .execute([destination])
        .map_err(|err| AppError::Migration(format!("database backup failed: {err}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIGRATION_ONE: &str = "CREATE TABLE sample (id TEXT PRIMARY KEY, name TEXT NOT NULL);";
    const MIGRATION_TWO: &str = "ALTER TABLE sample ADD COLUMN note TEXT;";
    const MIGRATION_BAD: &str = "CREATE TABLE partial (id TEXT); THIS IS NOT SQL;";

    fn migrations(entries: &'static [(&'static str, &'static str)]) -> Vec<Migration> {
        entries
            .iter()
            .enumerate()
            .map(|(index, (name, sql))| Migration {
                version: (index + 1) as i64,
                name,
                sql,
            })
            .collect()
    }

    #[test]
    fn failed_migration_rolls_back_schema_and_version() {
        let mut conn = Connection::open_in_memory().expect("open memory db");
        let list = migrations(&[("first", MIGRATION_ONE), ("bad", MIGRATION_BAD)]);
        assert!(migrate_with(&mut conn, &list, None).is_err());
        // First migration committed; second rolled back completely.
        assert_eq!(schema_version(&conn).expect("version"), 1);
        let partial_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'partial'",
                [],
                |row| row.get(0),
            )
            .expect("count partial table");
        assert_eq!(partial_exists, 0);
        let sample_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'sample'",
                [],
                |row| row.get(0),
            )
            .expect("count sample table");
        assert_eq!(sample_exists, 1);
    }

    #[test]
    fn upgrade_creates_backup_next_to_existing_database() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("omamuse.db");
        let mut conn = Connection::open(&db_path).expect("open db");

        let v1 = migrations(&[("first", MIGRATION_ONE)]);
        migrate_with(&mut conn, &v1, Some(&db_path)).expect("apply v1");
        assert_eq!(schema_version(&conn).expect("version"), 1);

        let v1_v2 = migrations(&[("first", MIGRATION_ONE), ("second", MIGRATION_TWO)]);
        migrate_with(&mut conn, &v1_v2, Some(&db_path)).expect("apply v2");
        assert_eq!(schema_version(&conn).expect("version"), 2);

        let backups: Vec<PathBuf> = fs::read_dir(dir.path())
            .expect("list dir")
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.starts_with("omamuse.backup-v1-") && name.ends_with(".db"))
                    .unwrap_or(false)
            })
            .collect();
        assert_eq!(backups.len(), 1, "expected one pre-upgrade backup");

        // The backup is a readable SQLite database containing the v1 table.
        let backup = Connection::open(&backups[0]).expect("open backup");
        let sample_exists: i64 = backup
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'sample'",
                [],
                |row| row.get(0),
            )
            .expect("backup table");
        assert_eq!(sample_exists, 1);
    }
}
