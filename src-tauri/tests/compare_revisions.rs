//! Comparing two stored revisions locally (FR-023).

use research_evaluator_lib::config::compare::{compare_revisions, SectionChange, StepState};
use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;
use serde_json::json;

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    // No consent and no key: a comparison must not need either.
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    (dir, path, store, project)
}

fn step(name: &str, score: Option<f64>, not_found: bool) -> serde_json::Value {
    json!({
        "step": name,
        "result": score.map(|s| json!({"score": s, "justification": "", "evidence": [], "recommendations": []})),
        "error": null,
        "not_found": not_found
    })
}

fn add(
    path: &std::path::Path,
    project: i64,
    at: &str,
    overall: Option<f64>,
    steps: Vec<serde_json::Value>,
    words: u64,
    sections: serde_json::Value,
) -> i64 {
    let payload = json!({
        "overall": overall,
        "steps": steps,
        "metrics": {"pages": null, "words": words, "sections": 6, "tables": 1},
        "language": "en"
    });
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, created_at, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?2, ?2, ?3, ?4, ?5)",
            rusqlite::params![project, at, sections.to_string(), overall, payload.to_string()],
        )
        .unwrap();
    connection.last_insert_rowid()
}

fn pair(path: &std::path::Path, project: i64) -> (i64, i64) {
    let a = add(
        path,
        project,
        "2026-01-01T10:00:00Z",
        Some(3.0),
        vec![
            step("problem", Some(3.0), false),
            step("results", Some(2.5), false),
            step("methodology", None, true),
        ],
        1000,
        json!({"problem": "h1", "results": "h2", "methodology": "h3"}),
    );
    let b = add(
        path,
        project,
        "2026-02-01T10:00:00Z",
        Some(4.0),
        vec![
            step("problem", Some(4.5), false),
            step("results", Some(2.5), false),
            step("methodology", Some(3.0), false),
        ],
        1400,
        json!({"problem": "h1x", "results": "h2", "conclusions": "h4"}),
    );
    (a, b)
}

#[test]
fn deltas_are_b_minus_a() {
    let (_dir, path, store, project) = setup();
    let (a, b) = pair(&path, project);
    let c = compare_revisions(&store, a, b).unwrap();
    assert_eq!(c.overall_delta, Some(1.0));
    let problem = c.steps.iter().find(|s| s.step == "problem").unwrap();
    assert_eq!(problem.delta, Some(1.5));
    let results = c.steps.iter().find(|s| s.step == "results").unwrap();
    assert_eq!(results.delta, Some(0.0));
    let words = c.metrics.iter().find(|m| m.metric == "words").unwrap();
    assert_eq!(
        (words.a, words.b, words.delta),
        (Some(1000.0), Some(1400.0), Some(400.0))
    );
    // A metric that is null on both sides (pages) has no delta.
    let pages = c.metrics.iter().find(|m| m.metric == "pages").unwrap();
    assert_eq!(pages.delta, None);
    assert_eq!(c.a.revision_id, a);
}

#[test]
fn swapping_the_revisions_flips_the_signs() {
    let (_dir, path, store, project) = setup();
    let (a, b) = pair(&path, project);
    let forward = compare_revisions(&store, a, b).unwrap();
    let backward = compare_revisions(&store, b, a).unwrap();
    assert_eq!(backward.overall_delta, Some(-1.0));
    for (f, r) in forward.steps.iter().zip(&backward.steps) {
        assert_eq!(f.delta.map(|d| -d + 0.0), r.delta.map(|d| d + 0.0));
    }
    let words = backward
        .metrics
        .iter()
        .find(|m| m.metric == "words")
        .unwrap();
    assert_eq!(words.delta, Some(-400.0));
    let added = |c: &research_evaluator_lib::config::compare::Comparison| {
        c.sections
            .iter()
            .find(|s| s.section == "conclusions")
            .unwrap()
            .change
    };
    assert_eq!(added(&forward), SectionChange::Added);
    assert_eq!(added(&backward), SectionChange::Removed);
}

#[test]
fn unchanged_sections_are_flagged_by_hash() {
    let (_dir, path, store, project) = setup();
    let (a, b) = pair(&path, project);
    let c = compare_revisions(&store, a, b).unwrap();
    let change = |name: &str| {
        c.sections
            .iter()
            .find(|s| s.section == name)
            .map(|s| s.change)
    };
    assert_eq!(change("problem"), Some(SectionChange::Changed));
    assert_eq!(change("results"), Some(SectionChange::Unchanged));
    assert_eq!(change("methodology"), Some(SectionChange::Removed));
    assert_eq!(change("conclusions"), Some(SectionChange::Added));
    assert_eq!(change("objectives"), None);
    // Sections come out in the order the evaluation reads them.
    let order: Vec<&str> = c.sections.iter().map(|s| s.section.as_str()).collect();
    assert_eq!(order, ["problem", "methodology", "results", "conclusions"]);
}

#[test]
fn a_step_not_found_in_one_side_is_reported_not_zero() {
    let (_dir, path, store, project) = setup();
    let (a, b) = pair(&path, project);
    let c = compare_revisions(&store, a, b).unwrap();
    let methodology = c.steps.iter().find(|s| s.step == "methodology").unwrap();
    assert_eq!(methodology.a, StepState::NotFound);
    assert_eq!(methodology.b, StepState::Scored);
    assert_eq!(methodology.a_score, None);
    assert_eq!(methodology.delta, None);
}

#[test]
fn compare_makes_no_llm_call() {
    // The comparison takes only the store: there is no provider, key or consent to call with.
    let (_dir, path, store, project) = setup();
    let (a, b) = pair(&path, project);
    assert!(compare_revisions(&store, a, b).is_ok());
    assert!(compare_revisions(&store, a, 999).is_err());
}
