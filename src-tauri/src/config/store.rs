//! The SQLite settings store: non-secret key/value settings. The API key is never stored here.

use std::fmt;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};

/// The migrations in order, each with its version. The database remembers the last applied
/// version in `PRAGMA user_version`. A new migration is a new file and a new entry; an applied
/// one is never edited.
const MIGRATIONS: &[(i32, &str)] = &[
    (1, include_str!("../../migrations/001_settings.sql")),
    (2, include_str!("../../migrations/002_evaluations.sql")),
    (3, include_str!("../../migrations/003_projects.sql")),
];

/// Why a store operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(String);

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "The settings database failed: {}", self.0)
    }
}

impl std::error::Error for StoreError {}

impl StoreError {
    /// An error that did not come from SQLite, such as a payload that could not be serialized.
    pub fn from_message(message: String) -> Self {
        Self(message)
    }
}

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
    /// Opens the database at `path`, creating the file and the tables if needed. The
    /// parent folder must exist.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::open_with_migrations(path, MIGRATIONS)
    }

    /// Like [`Store::open`] with an explicit migration list, so tests can exercise upgrades.
    /// Not part of the application API.
    #[doc(hidden)]
    pub fn open_with_migrations(
        path: &Path,
        migrations: &[(i32, &str)],
    ) -> Result<Self, StoreError> {
        let mut connection = Connection::open(path)?;
        // SQLite ignores foreign keys unless this is on, and it is per connection. Deleting a
        // project relies on it to remove the revisions.
        connection.pragma_update(None, "foreign_keys", true)?;
        migrate(&mut connection, migrations)?;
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

    /// Adds one saved evaluation and returns its id. `payload` is JSON text. The caller decides
    /// what the payload holds; see `config::history`.
    pub fn insert_evaluation(
        &self,
        file_name: Option<&str>,
        language: &str,
        overall: Option<f64>,
        payload: &str,
    ) -> Result<i64, StoreError> {
        let connection = self.lock();
        connection.execute(
            "INSERT INTO evaluations (file_name, language, overall, payload)
             VALUES (?1, ?2, ?3, ?4)",
            params![file_name, language, overall, payload],
        )?;
        Ok(connection.last_insert_rowid())
    }

    /// The number of saved evaluations.
    pub fn evaluation_count(&self) -> Result<i64, StoreError> {
        let connection = self.lock();
        Ok(connection.query_row("SELECT COUNT(*) FROM evaluations", [], |row| row.get(0))?)
    }

    /// Runs `work` on the connection. For the modules that own a table, such as `config::projects`.
    pub(super) fn with_connection<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, rusqlite::Error>,
    ) -> Result<T, StoreError> {
        let mut connection = self.lock();
        Ok(work(&mut connection)?)
    }

    /// Whether the connection enforces foreign keys. A diagnostic for tests.
    #[doc(hidden)]
    pub fn foreign_keys_enabled(&self) -> Result<bool, StoreError> {
        let connection = self.lock();
        Ok(connection.query_row("PRAGMA foreign_keys", [], |row| row.get::<_, i64>(0))? == 1)
    }

    /// The names of the user tables. A diagnostic for tests, not part of the application API.
    #[doc(hidden)]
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
    /// nowhere in the database. Not part of the application API.
    #[doc(hidden)]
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
        let mut saved = connection
            .prepare("SELECT created_at, file_name, language, overall, payload FROM evaluations")?;
        for row in saved.query_map([], |row| {
            Ok(format!(
                "evaluation {} {:?} {} {:?} {}
",
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<f64>>(3)?,
                row.get::<_, String>(4)?
            ))
        })? {
            text.push_str(&row?);
        }
        Ok(text)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .expect("the settings lock is not poisoned")
    }
}

/// Applies the migrations newer than the database, each in its own transaction, and records the
/// new version. A database from a newer version of the application is refused.
fn migrate(connection: &mut Connection, migrations: &[(i32, &str)]) -> Result<(), StoreError> {
    let current: i32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let latest = migrations
        .iter()
        .map(|(version, _)| *version)
        .max()
        .unwrap_or(0);
    if current > latest {
        return Err(StoreError(format!(
            "the database is from a newer version of the application (schema {current}, this version knows {latest})"
        )));
    }
    for (version, sql) in migrations.iter().filter(|(version, _)| *version > current) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }
    Ok(())
}

/// Opens `settings.db` inside `folder`, creating the folder if needed. The error names the file
/// and the cause, because a failure here ends the application at start-up.
pub fn open_settings_store(folder: &Path) -> Result<Store, String> {
    let file = folder.join("settings.db");
    std::fs::create_dir_all(folder).map_err(|error| {
        format!(
            "The settings folder {} could not be created: {error}",
            folder.display()
        )
    })?;
    Store::open(&file).map_err(|error| {
        format!(
            "The settings database {} could not be opened: {error}",
            file.display()
        )
    })
}
