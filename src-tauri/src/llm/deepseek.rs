use std::sync::Arc;
use std::time::Duration;

use super::{CompletionRequest, LlmError, LlmProvider};

/// The production DeepSeek endpoint.
pub const DEEPSEEK_BASE_URL: &str = "https://api.deepseek.com";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// A completion can take a while to write; this is longer than the key check.
const COMPLETION_TIMEOUT: Duration = Duration::from_secs(120);

/// The model every evaluation uses.
const MODEL: &str = "deepseek-chat";

/// Where the provider reads the API key when it needs one: the secret store in the app, a fixed
/// value in tests. `None` means no key is saved.
pub type KeySource = Arc<dyn Fn() -> Option<String> + Send + Sync>;

/// DeepSeek behind the [`LlmProvider`] trait. The base URL is a parameter so tests can point
/// the provider at a mock server.
pub struct DeepSeekProvider {
    base_url: String,
    client: reqwest::Client,
    completion_timeout: Duration,
    key_source: Option<KeySource>,
}

impl DeepSeekProvider {
    pub fn new(base_url: String) -> Self {
        Self::with_timeout(base_url, REQUEST_TIMEOUT)
    }

    /// Like [`DeepSeekProvider::new`] with a custom request timeout.
    pub fn with_timeout(base_url: String, timeout: Duration) -> Self {
        let client = reqwest::Client::builder()
            .timeout(timeout)
            // The key may only go to the configured address: never follow a redirect.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("the HTTP client configuration is valid");
        Self {
            base_url: base_url.trim_end_matches('/').to_owned(),
            client,
            completion_timeout: COMPLETION_TIMEOUT,
            key_source: None,
        }
    }

    /// Sets where `complete` reads the API key.
    pub fn with_key_source(mut self, key_source: KeySource) -> Self {
        self.key_source = Some(key_source);
        self
    }

    /// Sets the timeout of one completion.
    pub fn with_completion_timeout(mut self, timeout: Duration) -> Self {
        self.completion_timeout = timeout;
        self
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

/// A key is sent as `Authorization: Bearer <key>`, so it must be non-empty and a valid header
/// value (no newline or control characters). The provider never trims or alters the key.
fn is_valid_key(key: &str) -> bool {
    !key.is_empty() && reqwest::header::HeaderValue::from_str(&format!("Bearer {key}")).is_ok()
}

impl LlmProvider for DeepSeekProvider {
    /// Lists the models with the key: the call is authenticated but costs no tokens.
    async fn validate_key(&self, key: &str) -> Result<(), LlmError> {
        if !allows_sending_a_key(&self.base_url) {
            return Err(LlmError::Other(
                "The key is only sent over HTTPS, so the provider address was refused.".to_owned(),
            ));
        }
        if !is_valid_key(key) {
            return Err(LlmError::Other(
                "The key is empty or contains characters that are not allowed.".to_owned(),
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

    /// One chat completion at temperature 0 with a JSON answer. The key comes from the key
    /// source; with none saved the call fails as unauthorized and nothing is sent.
    async fn complete(&self, request: &CompletionRequest) -> Result<String, LlmError> {
        if !allows_sending_a_key(&self.base_url) {
            return Err(LlmError::Other(
                "The key is only sent over HTTPS, so the provider address was refused.".to_owned(),
            ));
        }
        let key = self
            .key_source
            .as_ref()
            .and_then(|source| source())
            .filter(|key| is_valid_key(key))
            .ok_or(LlmError::Unauthorized)?;
        let body = serde_json::json!({
            "model": MODEL,
            "temperature": 0,
            "stream": false,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": request.system },
                { "role": "user", "content": request.user },
            ],
        });
        let response = self
            .client
            .post(format!("{}/chat/completions", self.base_url))
            .bearer_auth(key)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .timeout(self.completion_timeout)
            .body(body.to_string())
            .send()
            .await
            .map_err(|error| map_send_error(&error))?;
        match response.status().as_u16() {
            200 => {}
            401 => return Err(LlmError::Unauthorized),
            429 => return Err(LlmError::RateLimited),
            status @ 500..=599 => return Err(LlmError::Server(status)),
            status => {
                return Err(LlmError::Other(format!(
                    "DeepSeek answered with an unexpected status {status}."
                )))
            }
        }
        let text = response.text().await.map_err(|_| LlmError::Unreachable)?;
        // The answer is never echoed in an error: it can hold document text.
        let malformed =
            || LlmError::Other("DeepSeek sent an answer that could not be read.".to_owned());
        let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| malformed())?;
        value["choices"][0]["message"]["content"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(malformed)
    }
}

/// Maps a failed HTTP exchange to the error the caller sees.
fn map_send_error(error: &reqwest::Error) -> LlmError {
    if error.is_timeout() || is_network_failure(error) {
        LlmError::Unreachable
    } else {
        LlmError::Other("The secure connection to DeepSeek failed.".to_owned())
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
