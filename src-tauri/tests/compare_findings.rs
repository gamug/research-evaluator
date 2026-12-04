//! The findings of each step in a comparison (FR-026): resolved, new and remaining, read from the
//! stored evaluations with no model call.

use research_evaluator_lib::config::compare::compare_revisions;
use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;
use serde_json::json;

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    (dir, path, store, project)
}

fn step(name: &str, recommendations: &[&str]) -> serde_json::Value {
    json!({
        "step": name,
        "result": {"score": 3.0, "justification": "", "evidence": ["q"], "recommendations": recommendations},
        "error": null,
        "not_found": false
    })
}

fn add(path: &std::path::Path, project: i64, at: &str, steps: Vec<serde_json::Value>) -> i64 {
    let payload = json!({"overall": 3.0, "steps": steps, "metrics": {}, "language": "en"});
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, created_at, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?2, ?2, '{}', 3.0, ?3)",
            rusqlite::params![project, at, payload.to_string()],
        )
        .unwrap();
    connection.last_insert_rowid()
}

#[test]
fn each_step_classes_its_findings() {
    let (_dir, path, store, project) = setup();
    let a = add(
        &path,
        project,
        "2026-01-01",
        vec![
            step(
                "problem",
                &[
                    "Define the problem statement.",
                    "Cite sources for the claim.",
                ],
            ),
            step("results", &["Report effect sizes."]),
        ],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        vec![
            step(
                "problem",
                &[
                    "Cite sources for the claim.",
                    "Narrow the scope of the study.",
                ],
            ),
            step("results", &["Report effect sizes."]),
        ],
    );
    let comparison = compare_revisions(&store, a, b).unwrap();
    let problem = comparison
        .steps
        .iter()
        .find(|s| s.step == "problem")
        .unwrap();
    assert_eq!(problem.findings.resolved, ["Define the problem statement."]);
    assert_eq!(problem.findings.new, ["Narrow the scope of the study."]);
    assert_eq!(problem.findings.remaining.len(), 1);
    let results = comparison
        .steps
        .iter()
        .find(|s| s.step == "results")
        .unwrap();
    assert!(results.findings.resolved.is_empty() && results.findings.new.is_empty());
    assert_eq!(results.findings.remaining.len(), 1);
}

#[test]
fn a_step_only_in_one_revision_has_all_its_findings_resolved_or_new() {
    let (_dir, path, store, project) = setup();
    let a = add(
        &path,
        project,
        "2026-01-01",
        vec![step("problem", &["Old advice here."])],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        vec![
            step("problem", &[]),
            step("methodology", &["Describe the sampling design."]),
        ],
    );
    let comparison = compare_revisions(&store, a, b).unwrap();
    let problem = comparison
        .steps
        .iter()
        .find(|s| s.step == "problem")
        .unwrap();
    assert_eq!(problem.findings.resolved, ["Old advice here."]);
    let method = comparison
        .steps
        .iter()
        .find(|s| s.step == "methodology")
        .unwrap();
    assert_eq!(method.findings.new, ["Describe the sampling design."]);
}

#[test]
fn a_step_that_failed_or_was_not_found_has_no_findings() {
    let (_dir, path, store, project) = setup();
    let failed = json!({"step": "problem", "result": null, "error": "x", "not_found": false});
    let a = add(&path, project, "2026-01-01", vec![failed]);
    let b = add(
        &path,
        project,
        "2026-02-01",
        vec![step("problem", &["Say what the problem is."])],
    );
    let comparison = compare_revisions(&store, a, b).unwrap();
    let problem = &comparison.steps[0];
    assert_eq!(problem.findings.new, ["Say what the problem is."]);
    assert!(problem.findings.resolved.is_empty());
}
