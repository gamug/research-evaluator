//! Asking the model which lines are section headings (FR-036), with a mocked provider: what is
//! sent, what answer is accepted, and that nothing is sent without consent or for a duplicate.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{
    estimate_outline_with, propose_outline_with, read_document_with, start_in_project_with,
    EvaluationSession, ProjectBinding,
};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::parser::outline::{OutlineEntry, OutlineSource};

/// Answers with the given texts in turn, the last one again when they run out.
struct Fake {
    answers: Vec<&'static str>,
    requests: Mutex<Vec<CompletionRequest>>,
}

impl Fake {
    fn answering(answers: &[&'static str]) -> Self {
        Self {
            answers: answers.to_vec(),
            requests: Mutex::default(),
        }
    }

    fn requests(&self) -> Vec<CompletionRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl LlmProvider for Fake {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, request: &CompletionRequest) -> Result<String, LlmError> {
        let mut requests = self.requests.lock().unwrap();
        requests.push(request.clone());
        let at = (requests.len() - 1).min(self.answers.len() - 1);
        Ok(self.answers[at].to_owned())
    }
}

const GOOD: &str = r#"{"headings":[{"line":4,"kind":"methodology"},{"line":0,"kind":"objectives"},{"line":4,"kind":"results"}]}"#;

fn source(lines: &[&str]) -> OutlineSource {
    let mut document = Document::new(FileKind::Pdf);
    document.paragraphs = vec!["the body".to_owned()];
    OutlineSource {
        document,
        lines: lines.iter().map(|line| (*line).to_owned()).collect(),
    }
}

fn thesis() -> OutlineSource {
    source(&["Goals", "Measure.", "", "More.", "How", "Ask them."])
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    (dir, store)
}

async fn propose(
    provider: &Fake,
    source: &OutlineSource,
) -> Result<Vec<(usize, SectionKind, String, usize)>, String> {
    let (_dir, store) = store();
    propose_outline_with(&store, provider, source, None, Duration::ZERO)
        .await
        .map(|proposal| {
            proposal
                .entries
                .into_iter()
                .map(|e| (e.line, e.kind, e.title, e.chars))
                .collect()
        })
}

#[tokio::test]
async fn only_the_numbered_opening_of_each_line_is_sent() {
    let long = "x".repeat(100);
    let provider = Fake::answering(&[r#"{"headings":[{"line":0,"kind":"objectives"}]}"#]);
    let source = source(&[
        "Goals",
        &long,
        "",
        "Text.",
        "More.",
        "References",
        "Smith (2020).",
    ]);

    propose(&provider, &source).await.unwrap();

    let request = &provider.requests()[0];
    assert!(request.system.contains("JSON"), "{}", request.system);
    let cut = "x".repeat(60);
    assert_eq!(
        request.user,
        format!("0| Goals\n1| {cut}\n3| Text.\n4| More.")
    );
}

#[tokio::test]
async fn a_reference_heading_on_a_contents_page_does_not_cut_the_request() {
    let provider = Fake::answering(&[r#"{"headings":[{"line":3,"kind":"objectives"}]}"#]);
    let source = source(&["References", "", "", "Goals", "One.", "Two.", "Three."]);

    propose(&provider, &source).await.unwrap();

    assert!(provider.requests()[0].user.contains("6| Three."));
}

#[tokio::test]
async fn the_proposal_gives_each_heading_once_in_file_order_with_its_size() {
    let provider = Fake::answering(&[GOOD]);

    let entries = propose(&provider, &thesis()).await.unwrap();

    assert_eq!(
        entries,
        vec![
            // "Measure." and "More." as two paragraphs of the section
            (0, SectionKind::Objectives, "Goals".to_owned(), 14),
            (4, SectionKind::Methodology, "How".to_owned(), 9),
        ]
    );
}

#[tokio::test]
async fn each_size_is_that_of_the_section_at_the_proposed_line() {
    // The first "References" is not chosen, but it still ends a section of its own.
    let provider = Fake::answering(&[
        r#"{"headings":[{"line":0,"kind":"objectives"},{"line":3,"kind":"other"}]}"#,
    ]);
    let source = source(&[
        "Goals",
        "References",
        "ab",
        "References",
        "abcdef",
        "References",
    ]);

    let entries = propose(&provider, &source).await.unwrap();

    let sizes: Vec<usize> = entries.iter().map(|entry| entry.3).collect();
    assert_eq!(sizes, vec![0, 6]);
}

#[tokio::test]
async fn an_unusable_answer_is_asked_for_once_more() {
    let provider = Fake::answering(&["not json", GOOD]);

    assert_eq!(propose(&provider, &thesis()).await.unwrap().len(), 2);
    assert_eq!(provider.requests().len(), 2);
}

#[tokio::test]
async fn an_answer_that_is_unusable_twice_is_refused() {
    for answer in [
        "not json",
        r#"{"headings":[{"line":99,"kind":"results"}]}"#,
        r#"{"headings":[{"line":2,"kind":"results"}]}"#,
        r#"{"headings":[{"line":0,"kind":"banana"}]}"#,
        r#"{"headings":[],"text":"rewritten"}"#,
    ] {
        let provider = Fake::answering(&[answer]);

        let refused = propose(&provider, &thesis()).await.unwrap_err();

        assert!(refused.contains("expected format"), "{answer}: {refused}");
        assert_eq!(provider.requests().len(), 2, "{answer}");
    }
}

#[tokio::test]
async fn a_proposal_with_no_heading_says_so() {
    let provider = Fake::answering(&[r#"{"headings":[]}"#]);

    let refused = propose(&provider, &thesis()).await.unwrap_err();

    assert!(refused.contains("no section heading"), "{refused}");
    assert_eq!(provider.requests().len(), 1);
}

#[tokio::test]
async fn nothing_is_sent_without_consent() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    let provider = Fake::answering(&[GOOD]);

    assert!(estimate_outline_with(&store, &thesis(), None).is_err());
    let refused = propose_outline_with(&store, &provider, &thesis(), None, Duration::ZERO).await;

    assert!(refused.is_err());
    assert!(provider.requests().is_empty());
}

#[tokio::test]
async fn a_file_already_evaluated_is_refused_before_anything_is_sent() {
    let (_dir, store) = store();
    let mut evaluated = thesis().document;
    evaluated.sections.push(Section {
        kind: SectionKind::Problem,
        title: "Problem".to_owned(),
        text: "text".to_owned(),
    });
    let scores = Fake::answering(&[
        r#"{"score":4,"justification":"j","evidence":["q"],"recommendations":["r"]}"#,
    ]);
    start_in_project_with(
        &store,
        &EvaluationSession::default(),
        &scores,
        evaluated,
        false,
        Some(ProjectBinding::new(None, None)),
        &|_| {},
    )
    .await
    .unwrap();
    let provider = Fake::answering(&[GOOD]);

    assert!(estimate_outline_with(&store, &thesis(), None).is_err());
    let refused = propose_outline_with(&store, &provider, &thesis(), None, Duration::ZERO).await;

    assert!(refused.is_err());
    assert!(provider.requests().is_empty());
}

#[tokio::test]
async fn a_file_with_no_text_is_refused_before_anything_is_sent() {
    let (_dir, store) = store();
    let mut scanned = source(&[]);
    scanned.document.paragraphs.clear();
    let provider = Fake::answering(&[r#"{"headings":[]}"#]);

    let refused = estimate_outline_with(&store, &scanned, None).unwrap_err();
    assert!(refused.contains("no text"), "{refused}");
    let refused = propose_outline_with(&store, &provider, &scanned, None, Duration::ZERO).await;

    assert!(refused.is_err());
    assert!(provider.requests().is_empty());
}

#[test]
fn the_estimate_is_positive_and_a_document_too_long_for_the_model_is_refused() {
    let (_dir, store) = store();

    let estimate = estimate_outline_with(&store, &thesis(), None).unwrap();
    assert!(estimate.usd > 0.0 && estimate.input_tokens > 0);

    let line = "a".repeat(60);
    let huge = source(&vec![line.as_str(); 100_000]);
    let refused = estimate_outline_with(&store, &huge, None).unwrap_err();
    assert!(refused.contains("too long"), "{refused}");
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn a_confirmed_outline_decides_the_sections_that_are_evaluated() {
    let path = fixture("thesis_en.pdf");
    let local = read_document_with(&path, None).unwrap();
    // What the window sends back.
    let entries: Vec<OutlineEntry> = serde_json::from_value(serde_json::json!([{
        "line": research_evaluator_lib::parser::parse_for_outline(&path)
            .unwrap()
            .lines
            .iter()
            .position(|line| *line == local.sections[0].title)
            .unwrap(),
        "kind": "literature_review",
        "title": local.sections[0].title,
    }]))
    .unwrap();

    let outlined = read_document_with(&path, Some(&entries)).unwrap();

    assert_eq!(outlined.sections[0].kind, SectionKind::LiteratureReview);
    assert_eq!(local.sections[0].kind, SectionKind::Problem);
    assert!(read_document_with(&path, Some(&[])).is_err());
}
