use std::time::Duration;

use super::{LlmError, LlmProvider};

/// The production DeepSeek endpoint.
pub const DEEPSEEK_BASE_URL: &str = "https://api.deepseek.com";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// DeepSeek behind the [`LlmProvider`] trait. The base URL is a parameter so tests can point
/// the provider at a mock server.
pub struct DeepSeekProvider {
    base_url: String,
    client: reqwest::Client,
}

impl DeepSeekProvider {
    pub fn new(base_url: String) -> Self {
        Self::with_timeout(base_url, REQUEST_TIMEOUT)
    }

    /// Like [`DeepSeekProvider::new`] with a custom request timeout.
    pub fn with_timeout(base_url: String, timeout: Duration) -> Self {
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .expect("the HTTP client configuration is valid");
        Self {
            base_url: base_url.trim_end_matches('/').to_owned(),
            client,
        }
    }
}

/// The key travels in a header, so it may only be sent over HTTPS. Plain HTTP is accepted for
/// loopback hosts only, which lets tests use a local mock server.
fn allows_sending_a_key(base_url: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(base_url) else {
        return false;
    };
    match url.scheme() {
        "https" => true,
        "http" => matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")),
        _ => false,
    }
}

impl LlmProvider for DeepSeekProvider {
    /// Lists the models with the key: the call is authenticated but costs no tokens.
    async fn validate_key(&self, key: &str) -> Result<(), LlmError> {
        if !allows_sending_a_key(&self.base_url) {
            return Err(LlmError::Other(
                "The key is only sent over HTTPS, so the provider address was refused.".to_owned(),
            ));
        }
        let response = self
            .client
            .get(format!("{}/models", self.base_url))
            .bearer_auth(key)
            .send()
            .await
            .map_err(|error| {
                if error.is_timeout() || is_network_failure(&error) {
                    LlmError::Unreachable
                } else {
                    LlmError::Other("The secure connection to DeepSeek failed.".to_owned())
                }
            })?;
        match response.status().as_u16() {
            200 => Ok(()),
            401 => Err(LlmError::Unauthorized),
            status => Err(LlmError::Other(format!(
                "DeepSeek answered with an unexpected status {status}."
            ))),
        }
    }
}

/// True when the request failed before any TLS or HTTP exchange: nothing is listening, the
/// name does not resolve, or the network is down. TLS and certificate errors are not.
fn is_network_failure(error: &reqwest::Error) -> bool {
    use std::io::ErrorKind::{
        AddrNotAvailable, ConnectionAborted, ConnectionRefused, ConnectionReset, NotConnected,
        TimedOut,
    };
    if !error.is_connect() {
        return false;
    }
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        if cause.to_string().contains("dns error") {
            return true;
        }
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            if matches!(
                io.kind(),
                AddrNotAvailable
                    | ConnectionAborted
                    | ConnectionRefused
                    | ConnectionReset
                    | NotConnected
                    | TimedOut
            ) {
                return true;
            }
        }
        source = cause.source();
    }
    false
}
