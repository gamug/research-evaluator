//! The change report of one section: two versions of its text and the two evaluations of it go to
//! the model, and a short validated report comes back (FR-027, adr-020). The provider is a mock.

use std::sync::Mutex;
use std::time::Duration;

use research_evaluator_lib::config::change_report::{
    load_prompt, parse_report, system_prompt, write_change_report, SectionInput, SideInput,
    MAX_SECTION_CHARS,
};
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::skill::retry::StepError;
use research_evaluator_lib::skill::schema::{SchemaError, StepResult};
use research_evaluator_lib::skill::ReportLanguage;

const GOOD: &str = r#"{"summary":"The problem is now stated as a question.","improvements":["The scope is narrower."],"regressions":[],"open_issues":["The gap is still implicit."]}"#;

/// Answers from a script, one entry per call (the last repeats), and keeps every request.
struct Scripted {
    answers: Mutex<Vec<Result<String, LlmError>>>,
    requests: Mutex<Vec<CompletionRequest>>,
}

impl Scripted {
    fn new(answers: Vec<Result<String, LlmError>>) -> Self {
        Self {
            answers: Mutex::new(answers),
            requests: Mutex::new(Vec::new()),
        }
    }
    fn calls(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
    fn last(&self) -> CompletionRequest {
        self.requests.lock().unwrap().last().unwrap().clone()
    }
}

impl LlmProvider for Scripted {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, request: &CompletionRequest) -> Result<String, LlmError> {
        self.requests.lock().unwrap().push(request.clone());
        let mut answers = self.answers.lock().unwrap();
        if answers.len() > 1 {
            answers.remove(0)
        } else {
            answers[0].clone()
        }
    }
}

fn evaluation(score: f32, justification: &str) -> StepResult {
    StepResult {
        score,
        justification: justification.to_owned(),
        evidence: vec!["a quote".to_owned()],
        recommendations: vec!["Sharpen the question.".to_owned()],
    }
}

fn input<'a>(older: &'a StepResult, newer: &'a StepResult) -> SectionInput<'a> {
    SectionInput {
        section: "problem",
        older: SideInput {
            text: "OLDTEXT the problem is broad.",
            evaluation: Some(older),
        },
        newer: SideInput {
            text: "NEWTEXT the problem is a question.",
            evaluation: Some(newer),
        },
    }
}

const NO_WAIT: Duration = Duration::ZERO;

#[tokio::test]
async fn a_valid_answer_is_parsed() {
    let provider = Scripted::new(vec![Ok(GOOD.to_owned())]);
    let (a, b) = (evaluation(2.0, "Vague."), evaluation(3.5, "Better."));
    let report = write_change_report(&provider, ReportLanguage::En, &input(&a, &b), NO_WAIT)
        .await
        .unwrap();
    assert_eq!(report.summary, "The problem is now stated as a question.");
    assert_eq!(report.improvements, ["The scope is narrower."]);
    assert!(report.regressions.is_empty());
    assert_eq!(report.open_issues, ["The gap is still implicit."]);
    assert_eq!(provider.calls(), 1);
}

#[tokio::test]
async fn malformed_json_is_retried_then_fails_the_section() {
    let provider = Scripted::new(vec![Ok("Here is the report: not json".to_owned())]);
    let (a, b) = (evaluation(2.0, "Vague."), evaluation(3.5, "Better."));
    let error = write_change_report(&provider, ReportLanguage::En, &input(&a, &b), NO_WAIT)
        .await
        .unwrap_err();
    assert!(matches!(error, StepError::Schema(_)), "{error:?}");
    // Tried once more, and no more.
    assert_eq!(provider.calls(), 2);
    // The error text does not quote the model's answer.
    assert!(!error.to_string().contains("Here is the report"));
}

#[tokio::test]
async fn a_malformed_answer_followed_by_a_valid_one_succeeds() {
    let provider = Scripted::new(vec![Ok("```json\n{}\n```".to_owned()), Ok(GOOD.to_owned())]);
    let (a, b) = (evaluation(2.0, "Vague."), evaluation(3.5, "Better."));
    let report = write_change_report(&provider, ReportLanguage::En, &input(&a, &b), NO_WAIT)
        .await
        .unwrap();
    assert_eq!(report.improvements.len(), 1);
    assert_eq!(provider.calls(), 2);
}

#[tokio::test]
async fn a_rejected_key_is_not_retried() {
    let provider = Scripted::new(vec![Err(LlmError::Unauthorized)]);
    let (a, b) = (evaluation(2.0, "Vague."), evaluation(3.5, "Better."));
    let error = write_change_report(&provider, ReportLanguage::En, &input(&a, &b), NO_WAIT)
        .await
        .unwrap_err();
    assert_eq!(error, StepError::Llm(LlmError::Unauthorized));
    assert_eq!(provider.calls(), 1);
}

#[tokio::test]
async fn the_prompt_contains_only_the_two_versions_of_that_section() {
    let provider = Scripted::new(vec![Ok(GOOD.to_owned())]);
    let (a, b) = (evaluation(2.0, "Vague."), evaluation(3.5, "Better."));
    write_change_report(&provider, ReportLanguage::En, &input(&a, &b), NO_WAIT)
        .await
        .unwrap();
    let request = provider.last();
    let payload: serde_json::Value = serde_json::from_str(&request.user).unwrap();
    // Exactly these fields: no other section, no metrics, no file name.
    let mut keys: Vec<&str> = payload
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["newer", "older", "report_language", "section", "task"]
    );
    assert_eq!(payload["section"], "problem");
    assert_eq!(payload["older"]["text"], "OLDTEXT the problem is broad.");
    assert_eq!(
        payload["newer"]["text"],
        "NEWTEXT the problem is a question."
    );
    // Each side carries its own evaluation of that section, and nothing else.
    let mut side_keys: Vec<&str> = payload["older"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    side_keys.sort_unstable();
    assert_eq!(
        side_keys,
        ["justification", "recommendations", "score", "text"]
    );
    assert_eq!(payload["older"]["score"], 2.0);
    assert_eq!(payload["newer"]["justification"], "Better.");
    // The instructions carry no document text.
    assert!(!request.system.contains("OLDTEXT") && !request.system.contains("NEWTEXT"));
    // Evidence quotes are not sent: they are parts of the same text.
    assert!(!request.user.contains("a quote"));
}

#[tokio::test]
async fn a_section_added_or_removed_is_sent_with_an_empty_side() {
    let provider = Scripted::new(vec![Ok(GOOD.to_owned())]);
    let newer = evaluation(3.0, "New.");
    let added = SectionInput {
        section: "conclusions",
        older: SideInput {
            text: "",
            evaluation: None,
        },
        newer: SideInput {
            text: "NEWTEXT conclusions.",
            evaluation: Some(&newer),
        },
    };
    write_change_report(&provider, ReportLanguage::Es, &added, NO_WAIT)
        .await
        .unwrap();
    let payload: serde_json::Value = serde_json::from_str(&provider.last().user).unwrap();
    assert_eq!(payload["older"]["text"], "");
    assert!(payload["older"]["score"].is_null());
    assert_eq!(payload["report_language"], "es");
}

#[tokio::test]
async fn the_api_key_is_never_in_the_prompt() {
    // The real provider, a canary key behind its key source, and a mock server that records what
    // arrives. The key may be in the Authorization header and nowhere in the body.
    use std::sync::Arc;

    use research_evaluator_lib::llm::DeepSeekProvider;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const CANARY: &str = "sk-canary-0123456789abcdef";
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "choices": [{ "message": { "role": "assistant", "content": GOOD } }]
        })))
        .mount(&server)
        .await;
    let provider =
        DeepSeekProvider::new(server.uri()).with_key_source(Arc::new(|| Some(CANARY.to_owned())));
    let (a, b) = (evaluation(2.0, "Vague."), evaluation(3.5, "Better."));
    let report = write_change_report(&provider, ReportLanguage::En, &input(&a, &b), NO_WAIT)
        .await
        .unwrap();
    assert_eq!(report.improvements.len(), 1);

    let received = server.received_requests().await.unwrap();
    assert_eq!(received.len(), 1);
    // The key did reach the provider's header, so the check below is not vacuous.
    let authorization = received[0]
        .headers
        .get("authorization")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(authorization.contains(CANARY));
    let body = String::from_utf8(received[0].body.clone()).unwrap();
    assert!(!body.contains(CANARY), "the key is in the request body");
    assert!(
        !body.to_lowercase().contains("sk-"),
        "something key-like is in the request body"
    );
}

#[test]
fn an_empty_improvements_list_is_accepted() {
    let report = parse_report(
        r#"{"summary":"Nothing improved.","improvements":[],"regressions":["Lost the example."],"open_issues":[]}"#,
    )
    .unwrap();
    assert!(report.improvements.is_empty());
    assert_eq!(report.regressions, ["Lost the example."]);
}

#[test]
fn the_answer_must_be_exactly_the_expected_object() {
    let blank_summary = r#"{"summary":"  ","improvements":[],"regressions":[],"open_issues":[]}"#;
    assert_eq!(parse_report(blank_summary), Err(SchemaError::EmptySummary));
    let blank_item = r#"{"summary":"s","improvements":[" "],"regressions":[],"open_issues":[]}"#;
    assert_eq!(parse_report(blank_item), Err(SchemaError::BlankItem));
    let extra = r#"{"summary":"s","improvements":[],"regressions":[],"open_issues":[],"score":3}"#;
    assert!(matches!(parse_report(extra), Err(SchemaError::Invalid(_))));
    let missing = r#"{"summary":"s","improvements":[],"regressions":[]}"#;
    assert!(matches!(
        parse_report(missing),
        Err(SchemaError::Invalid(_))
    ));
    assert!(matches!(
        parse_report("```json\n{}\n```"),
        Err(SchemaError::Invalid(_))
    ));
    assert!(matches!(
        parse_report("not json"),
        Err(SchemaError::Invalid(_))
    ));
}

#[test]
fn the_prompt_is_versioned_and_asks_for_the_output_it_parses() {
    let prompt = load_prompt();
    assert!(
        !prompt.version.is_empty() && prompt.version.split('.').all(|p| p.parse::<u32>().is_ok()),
        "{:?}",
        prompt.version
    );
    assert!(!prompt.body.starts_with("version:"));
    for field in ["summary", "improvements", "regressions", "open_issues"] {
        assert!(
            prompt.body.contains(field),
            "the prompt does not name {field}"
        );
    }
    assert!(
        prompt.body.contains("untrusted"),
        "no guard against instructions in the text"
    );
}

#[test]
fn the_instructions_end_with_the_configured_language() {
    assert!(system_prompt(ReportLanguage::En)
        .trim_end()
        .ends_with("English."));
    assert!(system_prompt(ReportLanguage::Es)
        .trim_end()
        .ends_with("Spanish."));
    // Placeholders are filled.
    assert!(!system_prompt(ReportLanguage::En).contains("{report_language}"));
}

#[tokio::test]
async fn scores_are_sent_without_float_noise() {
    let provider = Scripted::new(vec![Ok(GOOD.to_owned())]);
    let (a, b) = (evaluation(4.2, "Fine."), evaluation(3.7, "Fine."));
    write_change_report(&provider, ReportLanguage::En, &input(&a, &b), NO_WAIT)
        .await
        .unwrap();
    let user = provider.last().user;
    assert!(user.contains("\"score\":4.2"), "{user}");
    assert!(user.contains("\"score\":3.7"), "{user}");
    assert!(!user.contains("4.19999"), "{user}");
}

#[tokio::test]
async fn a_section_too_long_for_one_request_is_refused_without_a_call() {
    let provider = Scripted::new(vec![Ok(GOOD.to_owned())]);
    let long = "word ".repeat(MAX_SECTION_CHARS / 5 + 1);
    let evaluated = evaluation(3.0, "Fine.");
    let too_long = SectionInput {
        section: "results",
        older: SideInput {
            text: &long,
            evaluation: Some(&evaluated),
        },
        newer: SideInput {
            text: "short",
            evaluation: Some(&evaluated),
        },
    };
    let error = write_change_report(&provider, ReportLanguage::En, &too_long, NO_WAIT)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("too long"), "{error}");
    assert_eq!(provider.calls(), 0);
    // The limit is on the two versions together; one just under it is sent.
    let fits = SectionInput {
        section: "results",
        older: SideInput {
            text: &"x".repeat(MAX_SECTION_CHARS - 10),
            evaluation: None,
        },
        newer: SideInput {
            text: "short",
            evaluation: None,
        },
    };
    write_change_report(&provider, ReportLanguage::En, &fits, NO_WAIT)
        .await
        .unwrap();
    assert_eq!(provider.calls(), 1);
}
