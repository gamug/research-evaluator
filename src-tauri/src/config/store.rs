//! The SQLite settings store: non-secret key/value settings. The API key is never stored here.

use std::fmt;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};

/// The only migration so far; it creates the `settings` table.
const MIGRATION_001: &str = include_str!("../../migrations/001_settings.sql");

/// Why a store operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(String);

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "The settings database failed: {}", self.0)
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        Self(error.to_string())
    }
}

/// Key/value settings in a SQLite file. It is safe to share between threads.
pub struct Store {
    connection: Mutex<Connection>,
}

impl Store {
    /// Opens the database at `path`, creating the file and the `settings` table if needed. The
    /// parent folder must exist.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let connection = Connection::open(path)?;
        connection.execute_batch(MIGRATION_001)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, StoreError> {
        let connection = self.lock();
        Ok(connection
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    pub fn set(&self, key: &str, value: &str) -> Result<(), StoreError> {
        let connection = self.lock();
        connection.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// The names of the user tables, for diagnostics and tests.
    pub fn table_names(&self) -> Result<Vec<String>, StoreError> {
        let connection = self.lock();
        let mut statement = connection.prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
             ORDER BY name",
        )?;
        let names = statement
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;
        Ok(names)
    }

    /// Every schema statement and every setting as one text, so tests can prove that a secret is
    /// nowhere in the database.
    pub fn dump_text(&self) -> Result<String, StoreError> {
        let connection = self.lock();
        let mut text = String::new();
        let mut schema =
            connection.prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL")?;
        for sql in schema.query_map([], |row| row.get::<_, String>(0))? {
            text.push_str(&sql?);
            text.push('\n');
        }
        let mut rows = connection.prepare("SELECT key, value FROM settings")?;
        for row in rows.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })? {
            let (key, value) = row?;
            text.push_str(&format!("{key}={value}\n"));
        }
        Ok(text)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .expect("the settings lock is not poisoned")
    }
}
