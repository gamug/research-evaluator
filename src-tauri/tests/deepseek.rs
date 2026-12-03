//! The DeepSeek provider validates an API key against a mock HTTP server.

use research_evaluator_lib::llm::{DeepSeekProvider, LlmError, LlmProvider};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn server_answering(status: u16) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/models"))
        .and(header("authorization", "Bearer sk-test"))
        .respond_with(ResponseTemplate::new(status))
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn deepseek_accepts_a_200_key() {
    let server = server_answering(200).await;
    let provider = DeepSeekProvider::new(server.uri());
    assert_eq!(provider.validate_key("sk-test").await, Ok(()));
}

#[tokio::test]
async fn deepseek_rejects_a_401_key() {
    let server = server_answering(401).await;
    let provider = DeepSeekProvider::new(server.uri());
    assert_eq!(
        provider.validate_key("sk-test").await,
        Err(LlmError::Unauthorized)
    );
}

#[tokio::test]
async fn deepseek_reports_unreachable_on_network_error() {
    // Port 1 has no listener, and unlike a freed mock-server port it cannot be reused by a
    // test running in parallel.
    let provider = DeepSeekProvider::new("http://127.0.0.1:1".to_owned());
    assert_eq!(
        provider.validate_key("sk-test").await,
        Err(LlmError::Unreachable)
    );
}

#[tokio::test]
async fn deepseek_reports_other_errors_with_the_status() {
    let server = server_answering(500).await;
    let provider = DeepSeekProvider::new(server.uri());
    let error = provider.validate_key("sk-test").await.unwrap_err();
    assert!(matches!(&error, LlmError::Other(reason) if reason.contains("500")));
}
