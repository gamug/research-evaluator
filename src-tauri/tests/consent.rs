//! First-run consent: no evaluation until the notice is accepted, and acceptance survives a restart.

use research_evaluator_lib::commands::consent::{accept_consent_with, consent_accepted_with};
use research_evaluator_lib::config::store::Store;

#[test]
fn consent_is_not_accepted_on_the_first_launch() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    assert!(!consent_accepted_with(&store));
}

#[test]
fn accepting_consent_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    assert!(consent_accepted_with(&store));
}

#[test]
fn accepted_consent_persists_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    {
        let store = Store::open(&path).unwrap();
        accept_consent_with(&store).unwrap();
    }
    let restarted = Store::open(&path).unwrap();
    assert!(consent_accepted_with(&restarted));
}

#[test]
fn only_the_exact_accepted_value_counts_as_consent() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    store.set("consent_accepted", "false").unwrap();
    assert!(!consent_accepted_with(&store));
    store.set("consent_accepted", "yes").unwrap();
    assert!(!consent_accepted_with(&store));
}

#[test]
fn an_unusable_database_location_is_reported_with_the_path_and_the_cause() {
    use research_evaluator_lib::config::store::open_settings_store;
    let dir = tempfile::tempdir().unwrap();
    // A file where the folder should be: the folder cannot be created.
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, "not a folder").unwrap();
    let error = open_settings_store(&blocker.join("inner")).err().unwrap();
    assert!(error.contains("blocker"), "got {error}");
    assert!(error.contains("settings"), "got {error}");
}

#[test]
fn the_database_location_is_created_when_missing() {
    use research_evaluator_lib::config::store::open_settings_store;
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("a").join("b");
    let store = open_settings_store(&folder).unwrap();
    store.set("k", "v").unwrap();
    assert!(folder.join("settings.db").is_file());
}
