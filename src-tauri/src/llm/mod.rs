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
    /// The provider asked the caller to slow down (HTTP 429).
    RateLimited,
    /// The provider failed on its side (HTTP 5xx).
    Server(u16),
    /// Any other failure, with a reason safe to show to the user.
    Other(String),
}

impl fmt::Display for LlmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unauthorized => write!(f, "The API key was rejected."),
            Self::Unreachable => write!(f, "The provider could not be reached."),
            Self::RateLimited => write!(f, "The provider is busy; too many requests."),
            Self::Server(status) => write!(f, "The provider failed with status {status}."),
            Self::Other(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for LlmError {}

/// One request to the model: the instructions and the section text. The temperature is always 0
/// and the answer is requested as JSON, so a request cannot ask for anything else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionRequest {
    pub system: String,
    pub user: String,
}

/// A language-model provider.
pub trait LlmProvider {
    /// Checks that `key` is accepted by the provider, without spending tokens.
    fn validate_key(&self, key: &str) -> impl Future<Output = Result<(), LlmError>> + Send;

    /// Sends one request and returns the model's text. The provider reads the API key from the
    /// secret store itself; a caller never passes it.
    fn complete(
        &self,
        request: &CompletionRequest,
    ) -> impl Future<Output = Result<String, LlmError>> + Send;
}
