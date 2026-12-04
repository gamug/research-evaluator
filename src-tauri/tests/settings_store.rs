//! The settings store keeps non-secret settings in SQLite. The API key never goes there.

use research_evaluator_lib::commands::settings::save_with;
use research_evaluator_lib::config::secrets::{MemoryBackend, SecretStore};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};

#[test]
fn store_returns_none_for_a_missing_key() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    assert_eq!(store.get("consent_accepted"), Ok(None));
}

#[test]
fn store_round_trips_and_replaces_a_value() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    store.set("theme", "light").unwrap();
    assert_eq!(store.get("theme"), Ok(Some("light".to_owned())));
    store.set("theme", "dark").unwrap();
    assert_eq!(store.get("theme"), Ok(Some("dark".to_owned())));
}

#[test]
fn store_persists_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    {
        let store = Store::open(&path).unwrap();
        store.set("consent_accepted", "true").unwrap();
    }
    let reopened = Store::open(&path).unwrap();
    assert_eq!(
        reopened.get("consent_accepted"),
        Ok(Some("true".to_owned()))
    );
}

#[test]
fn opening_twice_does_not_lose_data_or_fail() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let first = Store::open(&path).unwrap();
    first.set("a", "1").unwrap();
    let second = Store::open(&path).unwrap();
    assert_eq!(second.get("a"), Ok(Some("1".to_owned())));
}

#[test]
fn store_reports_an_unusable_path() {
    let dir = tempfile::tempdir().unwrap();
    let missing_parent = dir.path().join("no-such-folder").join("settings.db");
    assert!(Store::open(&missing_parent).is_err());
}

#[test]
fn the_database_has_only_the_known_tables() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open(&path).unwrap();
    let tables = Store::open(&path).unwrap().table_names().unwrap();
    assert_eq!(
        tables,
        vec![
            "chat_messages".to_owned(),
            "chats".to_owned(),
            "chunk_vectors".to_owned(),
            "comparison_reports".to_owned(),
            "evaluations".to_owned(),
            "projects".to_owned(),
            "revision_chunks".to_owned(),
            "revision_index".to_owned(),
            "revisions".to_owned(),
            "settings".to_owned()
        ]
    );
}

struct AcceptingProvider;

impl LlmProvider for AcceptingProvider {
    async fn complete(&self, _request: &CompletionRequest) -> Result<String, LlmError> {
        Err(LlmError::Other("not used by this test".to_owned()))
    }

    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
}

#[tokio::test]
async fn settings_database_contains_no_api_key() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    store.set("consent_accepted", "true").unwrap();

    // Save a key through the WI-008 command logic; it goes to the secret store only.
    let secrets = SecretStore::new(MemoryBackend::default());
    save_with(&AcceptingProvider, &secrets, "sk-database-leak-check")
        .await
        .unwrap();
    assert!(secrets.load_api_key().unwrap().is_some());

    // No table, column or value in the database holds the key, and neither does the file.
    assert!(!store
        .dump_text()
        .unwrap()
        .contains("sk-database-leak-check"));
    drop(store);
    let bytes = std::fs::read(&path).unwrap();
    let needle = b"sk-database-leak-check";
    assert!(!bytes.windows(needle.len()).any(|window| window == needle));
}

fn user_version(path: &std::path::Path) -> i32 {
    let connection = rusqlite::Connection::open(path).unwrap();
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn a_fresh_database_is_at_the_latest_migration_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open(&path).unwrap();
    assert_eq!(user_version(&path), 9);
}

const CREATE: &str = "CREATE TABLE settings (key TEXT PRIMARY KEY NOT NULL, value TEXT NOT NULL);";

#[test]
fn a_migration_that_already_ran_is_not_run_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    // `CREATE TABLE` without IF NOT EXISTS fails if it is run a second time.
    let migrations = [(1, CREATE)];
    Store::open_with_migrations(&path, &migrations).unwrap();
    Store::open_with_migrations(&path, &migrations).unwrap();
    assert_eq!(user_version(&path), 1);
}

#[test]
fn only_the_newer_migrations_are_applied_on_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open_with_migrations(&path, &[(1, CREATE)]).unwrap();
    let upgraded = Store::open_with_migrations(
        &path,
        &[
            (1, CREATE),
            (2, "CREATE TABLE history (id INTEGER PRIMARY KEY);"),
        ],
    )
    .unwrap();
    assert_eq!(user_version(&path), 2);
    assert_eq!(
        upgraded.table_names().unwrap(),
        vec!["history".to_owned(), "settings".to_owned()]
    );
}

#[test]
fn a_failing_migration_is_rolled_back_and_reported() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open_with_migrations(&path, &[(1, CREATE)]).unwrap();
    let result = Store::open_with_migrations(
        &path,
        &[
            (1, CREATE),
            (2, "CREATE TABLE half_done (id INTEGER); THIS IS NOT SQL;"),
        ],
    );
    assert!(result.is_err());
    assert_eq!(user_version(&path), 1);
    let store = Store::open_with_migrations(&path, &[(1, CREATE)]).unwrap();
    assert_eq!(store.table_names().unwrap(), vec!["settings".to_owned()]);
}

#[test]
fn a_database_from_a_newer_version_of_the_app_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    {
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection.pragma_update(None, "user_version", 99).unwrap();
    }
    let error = Store::open(&path)
        .err()
        .expect("a newer database is refused");
    assert!(error.to_string().contains("newer"), "got {error}");
}
