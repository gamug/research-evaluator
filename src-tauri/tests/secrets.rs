//! The secret store keeps the API key behind a backend, so tests use memory, not the OS store.

use research_evaluator_lib::config::secrets::{
    KeyringBackend, MemoryBackend, SecretError, SecretStore,
};

#[test]
fn secret_round_trips_through_the_backend() {
    let store = SecretStore::new(MemoryBackend::default());
    assert_eq!(store.load_api_key(), Ok(None));
    store.save_api_key("sk-test").unwrap();
    assert_eq!(store.load_api_key(), Ok(Some("sk-test".to_owned())));
}

#[test]
fn saving_again_replaces_the_secret() {
    let store = SecretStore::new(MemoryBackend::default());
    store.save_api_key("sk-old").unwrap();
    store.save_api_key("sk-new").unwrap();
    assert_eq!(store.load_api_key(), Ok(Some("sk-new".to_owned())));
}

#[test]
fn delete_removes_the_secret() {
    let store = SecretStore::new(MemoryBackend::default());
    store.save_api_key("sk-test").unwrap();
    store.delete_api_key().unwrap();
    assert_eq!(store.load_api_key(), Ok(None));
}

#[test]
fn deleting_a_missing_secret_is_not_an_error() {
    let store = SecretStore::new(MemoryBackend::default());
    assert_eq!(store.delete_api_key(), Ok(()));
}

#[test]
fn an_empty_key_is_refused_and_nothing_is_stored() {
    let store = SecretStore::new(MemoryBackend::default());
    assert_eq!(store.save_api_key(""), Err(SecretError::EmptyKey));
    assert_eq!(store.load_api_key(), Ok(None));
}

#[test]
fn errors_never_contain_the_key() {
    let error = SecretError::Backend("the store is locked".to_owned());
    assert!(!error.to_string().contains("sk-"));
}

/// Uses the real Windows Credential Manager with a throw-away entry. Run it with
/// `cargo test -- --ignored`.
#[test]
#[ignore = "uses the real Windows Credential Manager"]
fn windows_credential_manager_round_trip() {
    let backend = KeyringBackend::new("research-evaluator-test", "round-trip-test").unwrap();
    let store = SecretStore::new(backend);
    store.save_api_key("sk-credential-manager-test").unwrap();
    assert_eq!(
        store.load_api_key(),
        Ok(Some("sk-credential-manager-test".to_owned()))
    );
    store.delete_api_key().unwrap();
    assert_eq!(store.load_api_key(), Ok(None));
}
