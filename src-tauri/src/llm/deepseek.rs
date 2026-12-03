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
        let client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .expect("the HTTP client configuration is valid");
        Self {
            base_url: base_url.trim_end_matches('/').to_owned(),
            client,
        }
    }
}

impl LlmProvider for DeepSeekProvider {
    /// Lists the models with the key: the call is authenticated but costs no tokens.
    async fn validate_key(&self, key: &str) -> Result<(), LlmError> {
        let response = self
            .client
            .get(format!("{}/models", self.base_url))
            .bearer_auth(key)
            .send()
            .await
            .map_err(|_| LlmError::Unreachable)?;
        match response.status().as_u16() {
            200 => Ok(()),
            401 => Err(LlmError::Unauthorized),
            status => Err(LlmError::Other(format!(
                "DeepSeek answered with an unexpected status {status}."
            ))),
        }
    }
}
