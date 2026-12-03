//! The API key lives only in the operating system's credential store (Windows Credential
//! Manager). It is never written to SQLite, to files or to logs.

use std::fmt;
use std::sync::Mutex;

/// The credential-store entry used by the application.
const SERVICE: &str = "research-evaluator";
const USER: &str = "deepseek-api-key";

/// Why a secret operation failed. Messages never contain the key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretError {
    /// An empty key cannot be stored.
    EmptyKey,
    /// The key has surrounding whitespace, spaces or control characters, so it could not be sent
    /// to the provider as it is.
    InvalidKey,
    /// The credential store failed; the text is safe to show.
    Backend(String),
}

impl fmt::Display for SecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => write!(f, "The API key is empty."),
            Self::InvalidKey => write!(f, "The API key contains characters that are not allowed."),
            Self::Backend(reason) => write!(f, "The credential store failed: {reason}"),
        }
    }
}

impl std::error::Error for SecretError {}

/// Where the secret is kept. The production backend is the Windows Credential Manager; tests
/// use memory.
pub trait SecretBackend {
    fn set(&self, secret: &str) -> Result<(), SecretError>;
    fn get(&self) -> Result<Option<String>, SecretError>;
    /// Deleting a secret that does not exist succeeds.
    fn delete(&self) -> Result<(), SecretError>;
}

/// The API key store, generic over its backend.
pub struct SecretStore<B: SecretBackend> {
    backend: B,
}

impl<B: SecretBackend> SecretStore<B> {
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    pub fn save_api_key(&self, key: &str) -> Result<(), SecretError> {
        if key.is_empty() {
            return Err(SecretError::EmptyKey);
        }
        if key.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(SecretError::InvalidKey);
        }
        self.backend.set(key).map_err(|error| redact(error, key))
    }

    pub fn load_api_key(&self) -> Result<Option<String>, SecretError> {
        self.backend.get()
    }

    pub fn delete_api_key(&self) -> Result<(), SecretError> {
        self.backend.delete()
    }
}

/// Removes the key from a backend error, so no caller can display or log it by accident.
fn redact(error: SecretError, key: &str) -> SecretError {
    match error {
        SecretError::Backend(reason) => SecretError::Backend(reason.replace(key, "[redacted]")),
        other => other,
    }
}

/// The store used by the application: the Windows Credential Manager.
pub fn os_store() -> Result<SecretStore<KeyringBackend>, SecretError> {
    Ok(SecretStore::new(KeyringBackend::new(SERVICE, USER)?))
}

/// The OS credential store, through the `keyring` crate.
pub struct KeyringBackend {
    entry: keyring::Entry,
}

impl KeyringBackend {
    pub fn new(service: &str, user: &str) -> Result<Self, SecretError> {
        let entry = keyring::Entry::new(service, user).map_err(backend_error)?;
        Ok(Self { entry })
    }
}

fn backend_error(error: keyring::Error) -> SecretError {
    SecretError::Backend(error.to_string())
}

impl SecretBackend for KeyringBackend {
    fn set(&self, secret: &str) -> Result<(), SecretError> {
        self.entry.set_password(secret).map_err(backend_error)
    }

    fn get(&self) -> Result<Option<String>, SecretError> {
        match self.entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(backend_error(error)),
        }
    }

    fn delete(&self) -> Result<(), SecretError> {
        match self.entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(backend_error(error)),
        }
    }
}

/// An in-memory backend for tests.
#[derive(Default)]
pub struct MemoryBackend {
    secret: Mutex<Option<String>>,
}

impl SecretBackend for MemoryBackend {
    fn set(&self, secret: &str) -> Result<(), SecretError> {
        *self.secret.lock().expect("the lock is not poisoned") = Some(secret.to_owned());
        Ok(())
    }

    fn get(&self) -> Result<Option<String>, SecretError> {
        Ok(self
            .secret
            .lock()
            .expect("the lock is not poisoned")
            .clone())
    }

    fn delete(&self) -> Result<(), SecretError> {
        *self.secret.lock().expect("the lock is not poisoned") = None;
        Ok(())
    }
}
