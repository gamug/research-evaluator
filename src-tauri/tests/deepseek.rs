//! The DeepSeek provider validates an API key against a mock HTTP server.

use std::time::Duration;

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
    assert!(
        !error.to_string().contains("sk-test"),
        "the key must not leak"
    );
}

#[tokio::test]
async fn deepseek_refuses_to_send_a_key_over_plain_http_to_a_remote_host() {
    let provider = DeepSeekProvider::new("http://api.example.com".to_owned());
    let error = provider.validate_key("sk-test").await.unwrap_err();
    assert!(matches!(&error, LlmError::Other(reason) if reason.contains("HTTPS")));
    assert!(
        !error.to_string().contains("sk-test"),
        "the key must not leak"
    );
}

#[tokio::test]
async fn deepseek_reports_a_tls_failure_as_a_secure_connection_error() {
    // The mock server speaks plain HTTP, so the TLS handshake on the same port fails.
    let server = server_answering(200).await;
    let address = server.uri().replace("http://", "https://");
    let provider = DeepSeekProvider::new(address);
    let error = provider.validate_key("sk-test").await.unwrap_err();
    assert!(
        matches!(&error, LlmError::Other(reason) if reason.contains("secure connection")),
        "got {error:?}"
    );
}

#[tokio::test]
async fn deepseek_reports_unreachable_on_timeout() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_millis(600)))
        .mount(&server)
        .await;
    let provider = DeepSeekProvider::with_timeout(server.uri(), Duration::from_millis(100));
    assert_eq!(
        provider.validate_key("sk-test").await,
        Err(LlmError::Unreachable)
    );
}

#[tokio::test]
async fn deepseek_does_not_follow_redirects() {
    let target = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&target)
        .await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(302)
                .insert_header("location", format!("{}/models", target.uri())),
        )
        .mount(&server)
        .await;
    let provider = DeepSeekProvider::new(server.uri());
    let error = provider.validate_key("sk-test").await.unwrap_err();
    assert!(matches!(&error, LlmError::Other(reason) if reason.contains("302")));
    assert!(target.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn deepseek_reports_a_key_with_invalid_characters() {
    let server = server_answering(200).await;
    let provider = DeepSeekProvider::new(server.uri());
    for key in ["sk-test\n", "sk-test\u{7f}", ""] {
        let error = provider.validate_key(key).await.unwrap_err();
        assert!(
            matches!(&error, LlmError::Other(reason) if reason.contains("characters")),
            "key {key:?} gave {error:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

/// Calls the real DeepSeek endpoint with an obviously fake key. It needs the network but no real
/// key, so it is skipped by default: run it with `cargo test -- --ignored`.
#[tokio::test]
#[ignore = "calls the real DeepSeek API"]
async fn deepseek_real_endpoint_rejects_a_fake_key() {
    let provider = DeepSeekProvider::new(research_evaluator_lib::llm::DEEPSEEK_BASE_URL.to_owned());
    assert_eq!(
        provider.validate_key("sk-this-is-a-fake-key-0000").await,
        Err(LlmError::Unauthorized)
    );
}
