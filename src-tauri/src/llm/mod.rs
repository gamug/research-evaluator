//! The language-model boundary. The rest of the application depends on [`LlmProvider`], never
//! on a vendor, so a second provider can be added without touching the evaluation code.

mod deepseek;

pub use deepseek::{DeepSeekProvider, DEEPSEEK_BASE_URL};

use std::fmt;
use std::future::Future;

/// Why a call to the provider failed. The messages never contain the API key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmError {
    /// The provider rejected the key.
    Unauthorized,
    /// The provider could not be reached (network down, DNS, timeout).
    Unreachable,
    /// Any other failure, with a reason safe to show to the user.
    Other(String),
}

impl fmt::Display for LlmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unauthorized => write!(f, "The API key was rejected."),
            Self::Unreachable => write!(f, "The provider could not be reached."),
            Self::Other(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for LlmError {}

/// A language-model provider.
pub trait LlmProvider {
    /// Checks that `key` is accepted by the provider, without spending tokens.
    fn validate_key(&self, key: &str) -> impl Future<Output = Result<(), LlmError>> + Send;
}
