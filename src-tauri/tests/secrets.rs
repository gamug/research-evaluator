//! The secret store keeps the API key behind a backend, so tests use memory, not the OS store.

use research_evaluator_lib::config::secrets::{
    KeyringBackend, MemoryBackend, SecretBackend, SecretError, SecretStore,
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
fn a_key_with_surrounding_whitespace_or_control_characters_is_refused() {
    let store = SecretStore::new(MemoryBackend::default());
    for key in [
        " sk-test",
        "sk-test ",
        "sk-test\n",
        "sk-te\u{7f}st",
        "sk te",
    ] {
        assert_eq!(
            store.save_api_key(key),
            Err(SecretError::InvalidKey),
            "{key:?}"
        );
    }
    assert_eq!(store.load_api_key(), Ok(None));
}

/// A backend that fails with a message containing the secret it was given.
struct FailingBackend;

impl SecretBackend for FailingBackend {
    fn set(&self, secret: &str) -> Result<(), SecretError> {
        Err(SecretError::Backend(format!("cannot store {secret}")))
    }
    fn get(&self) -> Result<Option<String>, SecretError> {
        Ok(None)
    }
    fn delete(&self) -> Result<(), SecretError> {
        Ok(())
    }
}

#[test]
fn backend_errors_never_contain_the_key() {
    let store = SecretStore::new(FailingBackend);
    let error = store.save_api_key("sk-secret-value").unwrap_err();
    assert!(matches!(error, SecretError::Backend(_)));
    assert!(
        !error.to_string().contains("sk-secret-value"),
        "got {error}"
    );
}

/// A throw-away Credential Manager entry with a unique name, deleted when the guard drops, even
/// if an assertion fails. It never touches the application's own entry.
struct TempEntry {
    store: SecretStore<KeyringBackend>,
    cleanup: KeyringBackend,
}

impl TempEntry {
    fn new(test: &str) -> Self {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let user = format!("{test}-{}-{n}", std::process::id());
        let service = "research-evaluator-test";
        Self {
            store: SecretStore::new(KeyringBackend::new(service, &user).unwrap()),
            cleanup: KeyringBackend::new(service, &user).unwrap(),
        }
    }
}

impl Drop for TempEntry {
    fn drop(&mut self) {
        let _ = self.cleanup.delete();
    }
}

// The tests below use the real Windows Credential Manager. Run them with
// `cargo test -- --ignored`.

#[test]
#[ignore = "uses the real Windows Credential Manager"]
fn windows_credential_manager_round_trip() {
    let entry = TempEntry::new("round-trip");
    entry
        .store
        .save_api_key("sk-credential-manager-test")
        .unwrap();
    assert_eq!(
        entry.store.load_api_key(),
        Ok(Some("sk-credential-manager-test".to_owned()))
    );
    entry.store.delete_api_key().unwrap();
    assert_eq!(entry.store.load_api_key(), Ok(None));
}

#[test]
#[ignore = "uses the real Windows Credential Manager"]
fn windows_credential_manager_load_of_a_missing_entry_returns_none() {
    let entry = TempEntry::new("missing-load");
    assert_eq!(entry.store.load_api_key(), Ok(None));
}

#[test]
#[ignore = "uses the real Windows Credential Manager"]
fn windows_credential_manager_delete_of_a_missing_entry_succeeds() {
    let entry = TempEntry::new("missing-delete");
    assert_eq!(entry.store.delete_api_key(), Ok(()));
}
