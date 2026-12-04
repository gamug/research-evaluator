//! Comparisons that cannot be made, and the fallback for a revision without text (FR-026).

use research_evaluator_lib::config::compare::{compare_revisions, SectionChange, StepState};
use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::revision_text::{write_chunks, NewChunk};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;
use serde_json::json;

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    (dir, path, store)
}

fn add(
    path: &std::path::Path,
    project: i64,
    at: &str,
    sections: serde_json::Value,
    steps: Vec<serde_json::Value>,
) -> i64 {
    let payload = json!({"overall": 3.0, "steps": steps, "metrics": {}, "language": "en"});
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, created_at, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?2, ?2, ?3, 3.0, ?4)",
            rusqlite::params![project, at, sections.to_string(), payload.to_string()],
        )
        .unwrap();
    connection.last_insert_rowid()
}

fn step(name: &str, score: f64, recommendations: &[&str]) -> serde_json::Value {
    json!({
        "step": name,
        "result": {"score": score, "justification": "", "evidence": ["q"], "recommendations": recommendations},
        "error": null,
        "not_found": false
    })
}

fn keep(store: &Store, revision: i64, parts: &[(&str, &str)]) {
    let chunks: Vec<NewChunk<'_>> = parts
        .iter()
        .map(|(section, text)| NewChunk { section, text })
        .collect();
    write_chunks(store, revision, &chunks).unwrap();
}

#[test]
fn the_same_revision_twice_is_refused() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let a = add(&path, project, "2026-01-01", json!({}), vec![]);
    let error = compare_revisions(&store, a, a).unwrap_err();
    assert_eq!(error, "Choose two different revisions to compare.");
}

#[test]
fn revisions_of_two_projects_are_refused() {
    let (_dir, path, store) = setup();
    let first = create_project(&store, "Thesis").unwrap();
    let second = create_project(&store, "Paper").unwrap();
    let a = add(&path, first, "2026-01-01", json!({}), vec![]);
    let b = add(&path, second, "2026-02-01", json!({}), vec![]);
    let error = compare_revisions(&store, a, b).unwrap_err();
    assert_eq!(
        error,
        "These revisions belong to different projects, so they cannot be compared."
    );
}

#[test]
fn an_unknown_revision_is_reported() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let a = add(&path, project, "2026-01-01", json!({}), vec![]);
    assert_eq!(
        compare_revisions(&store, a, 9999).unwrap_err(),
        "The revision does not exist."
    );
    assert_eq!(
        compare_revisions(&store, 9999, a).unwrap_err(),
        "The revision does not exist."
    );
}

#[test]
fn a_revision_without_text_falls_back_to_hashes_and_says_why() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem": "x"}),
        vec![],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({"problem": "y"}),
        vec![],
    );
    Connection::open(&path)
        .unwrap()
        .execute(
            "UPDATE revisions SET label = 'first draft' WHERE id = ?1",
            [a],
        )
        .unwrap();
    // Only the newer revision has its text.
    keep(&store, b, &[("problem", "New.")]);
    let comparison = compare_revisions(&store, a, b).unwrap();
    assert!(!comparison.text_available);
    let note = comparison.text_note.as_deref().expect("a reason is given");
    // The revision that lacks text is named, by its label and date, not by its position.
    assert!(note.contains("first draft"), "{note}");
    assert!(note.contains("2026-01-01"), "{note}");
    assert!(note.contains("Add"), "{note}");
    assert!(!note.contains("  "), "no stray spaces: {note}");
    // Passing them the other way round names the same revision.
    let swapped_note = compare_revisions(&store, b, a).unwrap().text_note.unwrap();
    assert!(swapped_note.contains("first draft"), "{swapped_note}");
    assert!(
        !swapped_note.contains("older") && !swapped_note.contains("newer"),
        "{swapped_note}"
    );
    // An unlabelled revision is named by its number.
    let bare = add(
        &path,
        project,
        "2026-05-01",
        json!({"problem": "q"}),
        vec![],
    );
    let unlabelled = compare_revisions(&store, bare, b)
        .unwrap()
        .text_note
        .unwrap();
    assert!(
        unlabelled.contains(&format!("Revision #{bare}")),
        "{unlabelled}"
    );
    // The hash-based result is still complete.
    assert_eq!(comparison.sections[0].change, SectionChange::Changed);
    assert!(comparison.sections[0].diff.is_none());

    // Neither has text: both are named.
    let c = add(
        &path,
        project,
        "2026-03-01",
        json!({"problem": "z"}),
        vec![],
    );
    let d = add(
        &path,
        project,
        "2026-04-01",
        json!({"problem": "w"}),
        vec![],
    );
    let both = compare_revisions(&store, c, d).unwrap();
    assert!(!both.text_available);
    let both_note = both.text_note.unwrap();
    assert!(both_note.contains("Neither"), "{both_note}");
}

#[test]
fn text_on_both_sides_needs_no_note() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem": "x"}),
        vec![],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({"problem": "y"}),
        vec![],
    );
    keep(&store, a, &[("problem", "Old.")]);
    keep(&store, b, &[("problem", "New.")]);
    let comparison = compare_revisions(&store, a, b).unwrap();
    assert!(comparison.text_available);
    assert!(comparison.text_note.is_none());
}

#[test]
fn a_section_present_in_only_one_revision_is_added_or_removed() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem": "x", "objectives": "o"}),
        vec![],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({"problem": "x", "conclusions": "c"}),
        vec![],
    );
    let comparison = compare_revisions(&store, a, b).unwrap();
    let change = |name: &str| {
        comparison
            .sections
            .iter()
            .find(|s| s.section == name)
            .unwrap()
            .change
    };
    assert_eq!(change("objectives"), SectionChange::Removed);
    assert_eq!(change("conclusions"), SectionChange::Added);
    assert_eq!(change("problem"), SectionChange::Unchanged);
}

#[test]
fn a_moved_section_is_not_reported_as_changed() {
    // The hashes are keyed by what the section is, not where it is, so moving it changes nothing.
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem": "x", "results": "r"}),
        vec![],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({"results": "r", "problem": "x"}),
        vec![],
    );
    keep(&store, a, &[("problem", "P."), ("results", "R.")]);
    keep(&store, b, &[("results", "R."), ("problem", "P.")]);
    let comparison = compare_revisions(&store, a, b).unwrap();
    assert!(comparison
        .sections
        .iter()
        .all(|s| s.change == SectionChange::Unchanged));
    assert!(comparison.sections.iter().all(|s| s.diff.is_none()));
}

#[test]
fn revisions_with_different_sets_of_steps_are_compared_step_by_step() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({}),
        vec![step("problem", 3.0, &[])],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({}),
        vec![step("problem", 4.0, &[]), step("results", 2.0, &[])],
    );
    let comparison = compare_revisions(&store, a, b).unwrap();
    let results = comparison
        .steps
        .iter()
        .find(|s| s.step == "results")
        .unwrap();
    assert_eq!(results.a, StepState::Missing);
    assert_eq!(results.b, StepState::Scored);
    assert_eq!(results.delta, None);
}

#[test]
fn the_order_only_flips_the_signs() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem": "x", "objectives": "o"}),
        vec![step(
            "problem",
            3.0,
            &["Define the scope clearly.", "Cite sources."],
        )],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({"problem": "y", "conclusions": "c"}),
        vec![step(
            "problem",
            4.5,
            &["Cite sources.", "Narrow the research question."],
        )],
    );
    keep(
        &store,
        a,
        &[
            ("problem", "Old paragraph.\n\nShared."),
            ("objectives", "Goal."),
        ],
    );
    keep(
        &store,
        b,
        &[
            ("problem", "Shared.\n\nNew paragraph, longer."),
            ("conclusions", "End."),
        ],
    );
    let forward = compare_revisions(&store, a, b).unwrap();
    let backward = compare_revisions(&store, b, a).unwrap();

    assert_eq!(forward.overall_delta.map(|d| -d), backward.overall_delta);
    assert_eq!(forward.text_available, backward.text_available);
    for (f, r) in forward.steps.iter().zip(&backward.steps) {
        assert_eq!(f.step, r.step);
        assert_eq!(f.delta.map(|d| -d), r.delta);
        assert_eq!(f.findings.resolved, r.findings.new);
        assert_eq!(f.findings.new, r.findings.resolved);
        assert_eq!(f.findings.remaining.len(), r.findings.remaining.len());
    }
    for (f, r) in forward.sections.iter().zip(&backward.sections) {
        assert_eq!(f.section, r.section);
        let expected = match f.change {
            SectionChange::Added => SectionChange::Removed,
            SectionChange::Removed => SectionChange::Added,
            other => other,
        };
        assert_eq!(r.change, expected);
        if let (Some(fd), Some(rd)) = (&f.diff, &r.diff) {
            assert_eq!(fd.words_delta, -rd.words_delta);
            assert_eq!(fd.added, rd.removed);
            assert_eq!(fd.removed, rd.added);
        }
    }
    for (f, r) in forward.metrics.iter().zip(&backward.metrics) {
        assert_eq!(f.delta.map(|d| -d), r.delta);
    }
}

#[test]
fn an_empty_section_in_one_revision_is_all_added_in_the_other() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    // The older revision had the heading and no body for `results`, so it has no chunk for it.
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem": "x", "results": "e"}),
        vec![],
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({"problem": "x", "results": "f"}),
        vec![],
    );
    keep(&store, a, &[("problem", "Same.")]);
    keep(
        &store,
        b,
        &[("problem", "Same."), ("results", "Now there are results.")],
    );
    let comparison = compare_revisions(&store, a, b).unwrap();
    assert!(comparison.text_available);
    let results = comparison
        .sections
        .iter()
        .find(|s| s.section == "results")
        .unwrap();
    assert_eq!(results.change, SectionChange::Changed);
    let diff = results
        .diff
        .as_ref()
        .expect("an empty section still has a diff");
    assert_eq!(diff.added, ["Now there are results."]);
    assert_eq!(diff.words_a, 0);
    assert_eq!(diff.words_b, 4);
    // And the other way round, the whole section is removed.
    let backward = compare_revisions(&store, b, a).unwrap();
    let back = backward
        .sections
        .iter()
        .find(|s| s.section == "results")
        .unwrap();
    assert_eq!(
        back.diff.as_ref().unwrap().removed,
        ["Now there are results."]
    );
}
