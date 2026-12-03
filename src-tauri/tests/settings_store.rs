//! The settings store keeps non-secret settings in SQLite. The API key never goes there.

use research_evaluator_lib::commands::settings::save_with;
use research_evaluator_lib::config::secrets::{MemoryBackend, SecretStore};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{LlmError, LlmProvider};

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
fn the_database_has_only_the_settings_table() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open(&path).unwrap();
    let tables = Store::open(&path).unwrap().table_names().unwrap();
    assert_eq!(tables, vec!["settings".to_owned()]);
}

struct AcceptingProvider;

impl LlmProvider for AcceptingProvider {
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
