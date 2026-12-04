//! The SQLite settings store: non-secret key/value settings. The API key is never stored here.

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension};

/// The migrations in order, each with its version. The database remembers the last applied
/// version in `PRAGMA user_version`. A new migration is a new file and a new entry; an applied
/// one is never edited.
const MIGRATIONS: &[(i32, &str)] = &[
    (1, include_str!("../../migrations/001_settings.sql")),
    (2, include_str!("../../migrations/002_evaluations.sql")),
    (3, include_str!("../../migrations/003_projects.sql")),
    (4, include_str!("../../migrations/004_revision_text.sql")),
    (5, include_str!("../../migrations/005_vectors.sql")),
    (
        6,
        include_str!("../../migrations/006_comparison_reports.sql"),
    ),
    (7, include_str!("../../migrations/007_chat.sql")),
    (
        8,
        include_str!("../../migrations/008_revisions_without_project.sql"),
    ),
    (9, include_str!("../../migrations/009_chats.sql")),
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

/// A revision about to be stored.
pub struct NewRevision<'a> {
    /// `None` for a revision that belongs to no project (Unfiled).
    pub project_id: Option<i64>,
    pub label: Option<&'a str>,
    pub file_name: Option<&'a str>,
    pub content_hash: &'a str,
    pub section_hashes: &'a str,
    pub overall: Option<f64>,
    pub payload: &'a str,
}

/// Key/value settings in a SQLite file. It is safe to share between threads. A clone shares the
/// same connection, so the background indexer and the commands see the same database.
#[derive(Clone)]
pub struct Store {
    connection: Arc<Mutex<Connection>>,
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
        // The vector table of migration 005 needs the extension in every connection.
        super::vectors::register_extension();
        let mut connection = Connection::open(path)?;
        // SQLite ignores foreign keys unless this is on, and it is per connection. Deleting a
        // project relies on it to remove the revisions.
        connection.pragma_update(None, "foreign_keys", true)?;
        migrate(&mut connection, migrations)?;
        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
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

    /// Adds a revision to a project and returns its id. `payload` is JSON text without the
    /// verbatim quotes; `section_hashes` is a JSON object of hashes. See `config::history`.
    pub fn insert_revision(&self, revision: &NewRevision<'_>) -> Result<i64, StoreError> {
        let connection = self.lock();
        connection.execute(
            "INSERT INTO revisions
               (project_id, label, file_name, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                revision.project_id,
                revision.label,
                revision.file_name,
                revision.content_hash,
                revision.section_hashes,
                revision.overall,
                revision.payload
            ],
        )?;
        Ok(connection.last_insert_rowid())
    }

    /// Replaces the scores of a revision, for a retried step. The content does not change. The
    /// change reports of any comparison that includes the revision are deleted in the same
    /// transaction: they were built on the evaluation that is being replaced.
    pub fn update_revision_result(
        &self,
        id: i64,
        overall: Option<f64>,
        payload: &str,
    ) -> Result<(), StoreError> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        let changed = transaction.execute(
            "UPDATE revisions SET overall = ?1, payload = ?2 WHERE id = ?3",
            params![overall, payload, id],
        )?;
        if changed == 0 {
            return Err(StoreError("the revision no longer exists".to_owned()));
        }
        transaction.execute(
            "DELETE FROM comparison_reports WHERE revision_a = ?1 OR revision_b = ?1",
            [id],
        )?;
        transaction.commit()?;
        Ok(())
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
        // sqlite-vec keeps its data in shadow tables named `chunk_vectors_*`; they are part of
        // `chunk_vectors`, not tables of their own.
        Ok(names
            .into_iter()
            .filter(|name| !name.starts_with("chunk_vectors_"))
            .collect())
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
///
/// Foreign keys are off while a migration runs, because rebuilding a table (SQLite cannot alter a
/// column in place) would otherwise delete, through `ON DELETE CASCADE`, every row that points at
/// the table being dropped. Before the transaction commits, `PRAGMA foreign_key_check` must not
/// find more broken references than there were before, so a migration cannot leave a new one
/// behind (one that was already there is left alone). They are turned on again whether or not
/// the migration worked.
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
        connection.pragma_update(None, "foreign_keys", false)?;
        let applied = apply_migration(connection, *version, sql);
        connection.pragma_update(None, "foreign_keys", true)?;
        applied?;
    }
    Ok(())
}

/// The number of rows that point at a row that does not exist, in the whole database.
fn broken_references(connection: &Connection) -> Result<i64, StoreError> {
    Ok(
        connection.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })?,
    )
}

fn apply_migration(connection: &mut Connection, version: i32, sql: &str) -> Result<(), StoreError> {
    // A row that was already broken before this migration is not this migration's doing, and
    // refusing to upgrade because of it would stop the application from starting.
    let before = broken_references(connection)?;
    let transaction = connection.transaction()?;
    transaction.execute_batch(sql)?;
    let after = broken_references(&transaction)?;
    if after > before {
        return Err(StoreError(format!(
            "migration {version} left {} row(s) that point at a row that does not exist",
            after - before
        )));
    }
    transaction.pragma_update(None, "user_version", version)?;
    transaction.commit()?;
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
