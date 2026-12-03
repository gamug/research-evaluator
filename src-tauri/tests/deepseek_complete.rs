//! `complete` sends one chat request with temperature 0 and JSON output, reads the key from the
//! key source (never from the caller) and maps failures to `LlmError`.

use std::sync::Arc;

use research_evaluator_lib::llm::{CompletionRequest, DeepSeekProvider, LlmError, LlmProvider};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn request() -> CompletionRequest {
    CompletionRequest {
        system: "You are a judge.".to_owned(),
        user: "Evaluate this.".to_owned(),
    }
}

fn provider(server: &MockServer) -> DeepSeekProvider {
    DeepSeekProvider::new(server.uri()).with_key_source(Arc::new(|| Some("sk-test".to_owned())))
}

fn answer(content: &str) -> serde_json::Value {
    serde_json::json!({ "choices": [{ "message": { "role": "assistant", "content": content } }] })
}

#[tokio::test]
async fn complete_sends_temperature_zero_and_the_model_deepseek_chat() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(header("authorization", "Bearer sk-test"))
        .respond_with(ResponseTemplate::new(200).set_body_json(answer("{\"score\":4}")))
        .mount(&server)
        .await;

    let text = provider(&server).complete(&request()).await.unwrap();
    assert_eq!(text, "{\"score\":4}");

    let received = server.received_requests().await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&received[0].body).unwrap();
    assert_eq!(body["model"], "deepseek-chat");
    assert_eq!(body["temperature"], 0);
    assert_eq!(body["response_format"]["type"], "json_object");
    assert_eq!(body["stream"], false);
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["messages"][0]["content"], "You are a judge.");
    assert_eq!(body["messages"][1]["role"], "user");
    assert_eq!(body["messages"][1]["content"], "Evaluate this.");
}

#[tokio::test]
async fn complete_maps_429_to_rate_limited() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(429))
        .mount(&server)
        .await;
    assert_eq!(
        provider(&server).complete(&request()).await,
        Err(LlmError::RateLimited)
    );
}

#[tokio::test]
async fn complete_maps_401_to_unauthorized() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    assert_eq!(
        provider(&server).complete(&request()).await,
        Err(LlmError::Unauthorized)
    );
}

#[tokio::test]
async fn complete_maps_5xx_to_a_server_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    assert_eq!(
        provider(&server).complete(&request()).await,
        Err(LlmError::Server(503))
    );
}

#[tokio::test]
async fn complete_without_a_stored_key_is_unauthorized_and_sends_nothing() {
    let server = MockServer::start().await;
    let provider = DeepSeekProvider::new(server.uri()).with_key_source(Arc::new(|| None));
    assert_eq!(
        provider.complete(&request()).await,
        Err(LlmError::Unauthorized)
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn complete_on_a_provider_with_no_key_source_is_unauthorized() {
    let server = MockServer::start().await;
    let provider = DeepSeekProvider::new(server.uri());
    assert_eq!(
        provider.complete(&request()).await,
        Err(LlmError::Unauthorized)
    );
}

#[tokio::test]
async fn complete_refuses_a_malformed_answer_without_echoing_it() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not json, SECRET-BODY"))
        .mount(&server)
        .await;
    let error = provider(&server).complete(&request()).await.unwrap_err();
    assert!(matches!(&error, LlmError::Other(_)));
    assert!(!error.to_string().contains("SECRET-BODY"));
}

#[tokio::test]
async fn complete_refuses_to_send_the_key_over_plain_http_to_a_remote_host() {
    let provider = DeepSeekProvider::new("http://api.example.com".to_owned())
        .with_key_source(Arc::new(|| Some("sk-test".to_owned())));
    let error = provider.complete(&request()).await.unwrap_err();
    assert!(matches!(&error, LlmError::Other(reason) if reason.contains("HTTPS")));
}

#[tokio::test]
async fn complete_does_not_leak_the_key_in_errors() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_string("bad sk-test"))
        .mount(&server)
        .await;
    let error = provider(&server).complete(&request()).await.unwrap_err();
    assert!(!error.to_string().contains("sk-test"));
}
