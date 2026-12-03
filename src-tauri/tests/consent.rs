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
