//! Estimating, confirming, running and storing the change reports of a comparison (FR-027,
//! adr-020). The provider is a mock; nothing here makes a real call.

use std::sync::Mutex;
use std::time::Duration;

use research_evaluator_lib::config::change_report::{
    estimate_change_reports, stored_change_reports, write_change_reports, ReportLock,
    ReportProgress, ReportStatus,
};
use research_evaluator_lib::config::projects::{create_project, delete_revision};
use research_evaluator_lib::config::revision_text::{write_chunks, NewChunk};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::skill::ReportLanguage;
use rusqlite::Connection;
use serde_json::json;

const GOOD: &str = r#"{"summary":"It changed.","improvements":["Clearer."],"regressions":[],"open_issues":["Still vague."]}"#;
const NO_WAIT: Duration = Duration::ZERO;

/// Answers per section: `fail` sections get an answer that is not JSON; the others a good report.
#[derive(Default)]
struct Provider {
    fail: Mutex<Vec<String>>,
    unauthorized: Mutex<bool>,
    requests: Mutex<Vec<CompletionRequest>>,
    /// Runs inside the first call, to change the world while a report is being written.
    during_call: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Provider {
    fn sections_called(&self) -> Vec<String> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .map(|r| {
                let payload: serde_json::Value = serde_json::from_str(&r.user).unwrap();
                payload["section"].as_str().unwrap().to_owned()
            })
            .collect()
    }
    fn calls(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
    fn failing(self, sections: &[&str]) -> Self {
        *self.fail.lock().unwrap() = sections.iter().map(|s| (*s).to_owned()).collect();
        self
    }
    fn heal(&self) {
        self.fail.lock().unwrap().clear();
    }
    fn clear(&self) {
        self.requests.lock().unwrap().clear();
    }
}

impl LlmProvider for Provider {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, request: &CompletionRequest) -> Result<String, LlmError> {
        self.requests.lock().unwrap().push(request.clone());
        if let Some(action) = self.during_call.lock().unwrap().take() {
            action();
        }
        if *self.unauthorized.lock().unwrap() {
            return Err(LlmError::Unauthorized);
        }
        let payload: serde_json::Value = serde_json::from_str(&request.user).unwrap();
        let section = payload["section"].as_str().unwrap().to_owned();
        if self.fail.lock().unwrap().contains(&section) {
            return Ok("this is not json".to_owned());
        }
        Ok(GOOD.to_owned())
    }
}

struct Pair {
    _dir: tempfile::TempDir,
    path: std::path::PathBuf,
    store: Store,
    project: i64,
    older: i64,
    newer: i64,
}

fn steps(texts: &[(&str, &str)]) -> Vec<serde_json::Value> {
    texts
        .iter()
        .map(|(step, justification)| {
            json!({
                "step": step,
                "result": {"score": 3.0, "justification": justification, "evidence": ["q"],
                           "recommendations": ["Do better."]},
                "error": null, "not_found": false
            })
        })
        .collect()
}

fn add(
    path: &std::path::Path,
    project: i64,
    at: &str,
    hashes: serde_json::Value,
    justification: &str,
) -> i64 {
    let payload = json!({
        "overall": 3.0,
        "steps": steps(&[
            ("problem", justification), ("objectives", justification), ("literature", justification),
            ("methodology", justification), ("results", justification),
        ]),
        "metrics": {}, "language": "en"
    });
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, created_at, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?2, ?2, ?3, 3.0, ?4)",
            rusqlite::params![project, at, hashes.to_string(), payload.to_string()],
        )
        .unwrap();
    connection.last_insert_rowid()
}

fn keep(store: &Store, revision: i64, parts: &[(&str, &str)]) {
    let chunks: Vec<NewChunk<'_>> = parts
        .iter()
        .map(|(s, t)| NewChunk {
            section: s,
            text: t,
        })
        .collect();
    write_chunks(store, revision, &chunks).unwrap();
}

/// Five sections; problem, methodology and results changed, objectives and the literature review
/// did not.
fn pair() -> Pair {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    let older = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem":"p1","objectives":"o","literature_review":"l","methodology":"m1","results":"r1"}),
        "old",
    );
    let newer = add(
        &path,
        project,
        "2026-02-01",
        json!({"problem":"p2","objectives":"o","literature_review":"l","methodology":"m2","results":"r2"}),
        "new",
    );
    keep(
        &store,
        older,
        &[
            ("problem", "Old problem."),
            ("objectives", "Same goals."),
            ("literature_review", "Same review."),
            ("methodology", "Old method."),
            ("results", "Old results."),
        ],
    );
    keep(
        &store,
        newer,
        &[
            ("problem", "New problem."),
            ("objectives", "Same goals."),
            ("literature_review", "Same review."),
            ("methodology", "New method."),
            ("results", "New results."),
        ],
    );
    Pair {
        _dir: dir,
        path,
        store,
        project,
        older,
        newer,
    }
}

async fn write(
    p: &Pair,
    provider: &Provider,
    confirmed: bool,
) -> Result<Vec<research_evaluator_lib::config::change_report::SectionReport>, String> {
    write_change_reports(
        &p.store,
        provider,
        p.older,
        p.newer,
        ReportLanguage::En,
        confirmed,
        NO_WAIT,
        &|_| {},
        &ReportLock::default(),
    )
    .await
}

#[tokio::test]
async fn three_changed_and_two_unchanged_sections_make_three_calls() {
    let p = pair();
    let provider = Provider::default();
    let outcome = write(&p, &provider, true).await.unwrap();
    assert_eq!(provider.calls(), 3);
    let mut called = provider.sections_called();
    called.sort();
    assert_eq!(called, ["methodology", "problem", "results"]);
    assert_eq!(outcome.len(), 3);
    assert!(outcome
        .iter()
        .all(|s| s.report.is_some() && s.error.is_none() && !s.reused));
    // Stored in the order the sections are read.
    assert_eq!(
        outcome
            .iter()
            .map(|s| s.section.as_str())
            .collect::<Vec<_>>(),
        ["problem", "methodology", "results"]
    );
}

#[tokio::test]
async fn each_call_holds_only_its_section() {
    let p = pair();
    let provider = Provider::default();
    write(&p, &provider, true).await.unwrap();
    for request in provider.requests.lock().unwrap().iter() {
        let payload: serde_json::Value = serde_json::from_str(&request.user).unwrap();
        let section = payload["section"].as_str().unwrap();
        let text = request.user.clone();
        // The two versions of this section, and nothing of the sections that did not change.
        assert!(
            !text.contains("Same goals") && !text.contains("Same review"),
            "{section}"
        );
        assert!(
            payload["older"]["justification"] == "old"
                && payload["newer"]["justification"] == "new"
        );
    }
    let problem = provider.requests.lock().unwrap()[0].user.clone();
    assert!(problem.contains("Old problem.") && problem.contains("New problem."));
    assert!(!problem.contains("Old method.") && !problem.contains("New method."));
}

#[tokio::test]
async fn nothing_is_called_without_confirmation() {
    let p = pair();
    let provider = Provider::default();
    let error = write(&p, &provider, false).await.unwrap_err();
    assert!(error.contains("Confirmation is required"), "{error}");
    assert!(error.contains("3"), "{error}");
    assert_eq!(provider.calls(), 0);
    assert!(stored_change_reports(&p.store, p.older, p.newer)
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn a_failed_section_does_not_lose_the_others() {
    let p = pair();
    let provider = Provider::default().failing(&["results"]);
    let outcome = write(&p, &provider, true).await.unwrap();
    assert_eq!(outcome.len(), 3);
    let results = outcome.iter().find(|s| s.section == "results").unwrap();
    assert!(results.report.is_none());
    assert!(
        results.error.as_deref().unwrap().contains("format"),
        "{:?}",
        results.error
    );
    assert!(outcome.iter().filter(|s| s.report.is_some()).count() == 2);
    // The two that worked are kept, the failed one is not stored.
    let stored = stored_change_reports(&p.store, p.older, p.newer).unwrap();
    assert_eq!(
        stored
            .iter()
            .map(|s| s.section.as_str())
            .collect::<Vec<_>>(),
        ["problem", "methodology"]
    );
}

#[tokio::test]
async fn a_retry_calls_only_the_failed_section() {
    let p = pair();
    let provider = Provider::default().failing(&["results"]);
    write(&p, &provider, true).await.unwrap();
    provider.heal();
    provider.clear();
    let outcome = write(&p, &provider, true).await.unwrap();
    assert_eq!(provider.sections_called(), ["results"]);
    assert_eq!(outcome.len(), 3);
    assert!(outcome.iter().all(|s| s.report.is_some()));
    assert_eq!(outcome.iter().filter(|s| s.reused).count(), 2);
}

#[tokio::test]
async fn a_stored_report_is_reused_with_no_call() {
    let p = pair();
    let provider = Provider::default();
    write(&p, &provider, true).await.unwrap();
    provider.clear();
    // Reopening needs no confirmation, because it costs nothing.
    let again = write(&p, &provider, false).await.unwrap();
    assert_eq!(provider.calls(), 0);
    assert_eq!(again.len(), 3);
    assert!(again.iter().all(|s| s.reused && s.report.is_some()));
    // And reading them is free too.
    assert_eq!(
        stored_change_reports(&p.store, p.older, p.newer)
            .unwrap()
            .len(),
        3
    );
}

#[tokio::test]
async fn the_order_of_the_two_revisions_does_not_matter() {
    let p = pair();
    let provider = Provider::default();
    write(&p, &provider, true).await.unwrap();
    provider.clear();
    // Given newest first, the same reports are found and nothing is sent.
    let swapped = write_change_reports(
        &p.store,
        &provider,
        p.newer,
        p.older,
        ReportLanguage::En,
        false,
        NO_WAIT,
        &|_| {},
        &ReportLock::default(),
    )
    .await
    .unwrap();
    assert_eq!(provider.calls(), 0);
    assert_eq!(swapped.len(), 3);
    assert_eq!(
        stored_change_reports(&p.store, p.newer, p.older)
            .unwrap()
            .len(),
        3
    );
}

#[tokio::test]
async fn the_older_version_is_sent_as_older_whatever_the_order_given() {
    let p = pair();
    let provider = Provider::default();
    write_change_reports(
        &p.store,
        &provider,
        p.newer,
        p.older,
        ReportLanguage::En,
        true,
        NO_WAIT,
        &|_| {},
        &ReportLock::default(),
    )
    .await
    .unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(&provider.requests.lock().unwrap()[0].user).unwrap();
    assert!(payload["older"]["text"]
        .as_str()
        .unwrap()
        .starts_with("Old"));
    assert!(payload["newer"]["text"]
        .as_str()
        .unwrap()
        .starts_with("New"));
}

#[test]
fn deleting_a_revision_deletes_its_reports() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let p = pair();
    let provider = Provider::default();
    rt.block_on(write(&p, &provider, true)).unwrap();
    let count = |sql: &str| -> i64 {
        Connection::open(&p.path)
            .unwrap()
            .query_row(sql, [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(count("SELECT COUNT(*) FROM comparison_reports"), 3);
    delete_revision(&p.store, p.older).unwrap();
    assert_eq!(count("SELECT COUNT(*) FROM comparison_reports"), 0);
}

#[test]
fn deleting_the_project_deletes_the_reports_too() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let p = pair();
    let provider = Provider::default();
    rt.block_on(write(&p, &provider, true)).unwrap();
    research_evaluator_lib::config::projects::delete_project(&p.store, p.project).unwrap();
    let remaining: i64 = Connection::open(&p.path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM comparison_reports", [], |r| r.get(0))
        .unwrap();
    assert_eq!(remaining, 0);
}

#[tokio::test]
async fn a_revision_without_text_is_refused_for_reports() {
    let p = pair();
    let bare = add(
        &p.path,
        p.project,
        "2026-03-01",
        json!({"problem":"p3"}),
        "x",
    );
    let provider = Provider::default();
    let error = write_change_reports(
        &p.store,
        &provider,
        p.older,
        bare,
        ReportLanguage::En,
        true,
        NO_WAIT,
        &|_| {},
        &ReportLock::default(),
    )
    .await
    .unwrap_err();
    assert!(error.contains("no stored text"), "{error}");
    assert_eq!(provider.calls(), 0);
    let estimate = estimate_change_reports(&p.store, p.older, bare).unwrap_err();
    assert!(estimate.contains("no stored text"), "{estimate}");
}

#[tokio::test]
async fn the_estimate_counts_the_calls_and_the_cost_before_any_call() {
    let p = pair();
    let estimate = estimate_change_reports(&p.store, p.older, p.newer).unwrap();
    assert_eq!(estimate.calls, 3);
    assert_eq!(estimate.reused, 0);
    assert!(estimate.input_tokens > 0 && estimate.output_tokens > 0 && estimate.usd > 0.0);
    assert_eq!(estimate.sections, ["problem", "methodology", "results"]);
    // After the reports are stored there is nothing left to pay for.
    let provider = Provider::default();
    write(&p, &provider, true).await.unwrap();
    let after = estimate_change_reports(&p.store, p.older, p.newer).unwrap();
    assert_eq!(after.calls, 0);
    assert_eq!(after.reused, 3);
    assert_eq!(after.usd, 0.0);
}

#[tokio::test]
async fn changing_the_evaluation_of_a_revision_drops_its_reports() {
    let p = pair();
    let provider = Provider::default();
    write(&p, &provider, true).await.unwrap();
    // A retried step replaces the stored evaluation, so a report built on the old one is stale.
    p.store
        .update_revision_result(
            p.newer,
            Some(4.0),
            r#"{"overall":4.0,"steps":[],"metrics":{},"language":"en"}"#,
        )
        .unwrap();
    assert!(stored_change_reports(&p.store, p.older, p.newer)
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn a_rejected_key_stops_the_remaining_sections_without_calls() {
    let p = pair();
    let provider = Provider::default();
    *provider.unauthorized.lock().unwrap() = true;
    let outcome = write(&p, &provider, true).await.unwrap();
    assert_eq!(provider.calls(), 1);
    assert_eq!(outcome.len(), 3);
    assert!(outcome
        .iter()
        .all(|s| s.report.is_none() && s.error.is_some()));
}

#[tokio::test]
async fn progress_is_reported_for_every_section() {
    let p = pair();
    let provider = Provider::default().failing(&["methodology"]);
    let seen: Mutex<Vec<ReportProgress>> = Mutex::new(Vec::new());
    write_change_reports(
        &p.store,
        &provider,
        p.older,
        p.newer,
        ReportLanguage::En,
        true,
        NO_WAIT,
        &|progress| seen.lock().unwrap().push(progress),
        &ReportLock::default(),
    )
    .await
    .unwrap();
    let seen = seen.into_inner().unwrap();
    // Every event names the pair, older first, so a window can tell whose progress it is.
    assert!(seen
        .iter()
        .all(|s| s.revision_a == p.older && s.revision_b == p.newer));
    let of = |section: &str| -> Vec<ReportStatus> {
        seen.iter()
            .filter(|s| s.section == section)
            .map(|s| s.status)
            .collect()
    };
    assert_eq!(
        of("problem"),
        [
            ReportStatus::Pending,
            ReportStatus::Running,
            ReportStatus::Done
        ]
    );
    assert_eq!(
        of("methodology"),
        [
            ReportStatus::Pending,
            ReportStatus::Running,
            ReportStatus::Failed
        ]
    );
    // Every section was announced before the first one started.
    assert!(seen[..3].iter().all(|s| s.status == ReportStatus::Pending));
}

#[tokio::test]
async fn two_runs_for_the_same_pair_do_not_overlap() {
    let p = pair();
    let provider = Provider::default();
    let lock = ReportLock::default();
    let held = lock
        .acquire(p.older, p.newer)
        .expect("the first run takes the lock");
    let error = write_change_reports(
        &p.store,
        &provider,
        p.older,
        p.newer,
        ReportLanguage::En,
        true,
        NO_WAIT,
        &|_| {},
        &lock,
    )
    .await
    .unwrap_err();
    assert!(error.contains("already being written"), "{error}");
    assert_eq!(provider.calls(), 0);
    drop(held);
    assert!(lock.acquire(p.older, p.newer).is_some());
}

#[tokio::test]
async fn a_comparison_with_no_changed_section_needs_no_call_and_no_confirmation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    let hashes = json!({"problem":"p"});
    let a = add(&path, project, "2026-01-01", hashes.clone(), "x");
    let b = add(&path, project, "2026-02-01", hashes, "x");
    keep(&store, a, &[("problem", "Same.")]);
    keep(&store, b, &[("problem", "Same.")]);
    let provider = Provider::default();
    let outcome = write_change_reports(
        &store,
        &provider,
        a,
        b,
        ReportLanguage::En,
        false,
        NO_WAIT,
        &|_| {},
        &ReportLock::default(),
    )
    .await
    .unwrap();
    assert!(outcome.is_empty());
    assert_eq!(provider.calls(), 0);
}

#[tokio::test]
async fn a_report_that_cannot_be_stored_fails_its_section_and_keeps_the_run_going() {
    let p = pair();
    let provider = Provider::default();
    // While the first section is being written, the older revision is deleted from under the run.
    let (path, older) = (p.path.clone(), p.older);
    *provider.during_call.lock().unwrap() = Some(Box::new(move || {
        let connection = Connection::open(&path).unwrap();
        connection
            .pragma_update(None, "foreign_keys", true)
            .unwrap();
        connection
            .execute("DELETE FROM revisions WHERE id = ?1", [older])
            .unwrap();
    }));
    let outcome = write(&p, &provider, true).await.unwrap();
    assert_eq!(outcome.len(), 3, "every section is accounted for");
    assert!(outcome
        .iter()
        .all(|s| s.report.is_none() && s.error.is_some()));
}

#[tokio::test]
async fn a_report_says_the_language_it_was_written_in() {
    let p = pair();
    let provider = Provider::default().failing(&["methodology"]);
    let written = write(&p, &provider, true).await.unwrap();
    for section in &written {
        let expected = if section.report.is_some() {
            Some("en")
        } else {
            None
        };
        assert_eq!(section.language.as_deref(), expected, "{}", section.section);
    }
    let stored = stored_change_reports(&p.store, p.older, p.newer).unwrap();
    assert_eq!(stored.len(), 2, "the failed section has nothing stored");
    assert!(stored.iter().all(|s| s.language.as_deref() == Some("en")));
}
