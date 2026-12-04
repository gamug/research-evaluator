//! The text changes of each section in a comparison (FR-026): read from the text kept with each
//! revision, never from a model.

use research_evaluator_lib::config::compare::{compare_revisions, SectionChange};
use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::revision_text::{write_chunks, NewChunk};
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

fn add(path: &std::path::Path, project: i64, at: &str, sections: serde_json::Value) -> i64 {
    let payload = json!({"overall": 3.0, "steps": [], "metrics": {}, "language": "en"});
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

fn keep(store: &Store, revision: i64, parts: &[(&str, &str)]) {
    let chunks: Vec<NewChunk<'_>> = parts
        .iter()
        .map(|(section, text)| NewChunk { section, text })
        .collect();
    write_chunks(store, revision, &chunks).unwrap();
}

#[test]
fn a_changed_section_carries_its_text_diff() {
    let (_dir, path, store, project) = setup();
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem": "x", "results": "r"}),
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({"problem": "y", "results": "r"}),
    );
    keep(
        &store,
        a,
        &[
            ("problem", "Old framing."),
            ("problem", "Shared."),
            ("results", "Same."),
        ],
    );
    keep(
        &store,
        b,
        &[
            ("problem", "Shared."),
            ("problem", "New framing, longer."),
            ("results", "Same."),
        ],
    );
    let comparison = compare_revisions(&store, a, b).unwrap();
    let problem = comparison
        .sections
        .iter()
        .find(|s| s.section == "problem")
        .unwrap();
    assert_eq!(problem.change, SectionChange::Changed);
    let diff = problem
        .diff
        .as_ref()
        .expect("a changed section with text has a diff");
    assert_eq!(diff.removed, ["Old framing."]);
    assert_eq!(diff.added, ["New framing, longer."]);
    assert_eq!(diff.paragraphs_kept, 1);
    assert_eq!(diff.words_a, 3);
    assert_eq!(diff.words_b, 4);
    assert_eq!(diff.words_delta, 1);
}

#[test]
fn an_unchanged_section_has_no_diff() {
    let (_dir, path, store, project) = setup();
    let a = add(&path, project, "2026-01-01", json!({"results": "r"}));
    let b = add(&path, project, "2026-02-01", json!({"results": "r"}));
    keep(&store, a, &[("results", "Same.")]);
    keep(&store, b, &[("results", "Same.")]);
    let comparison = compare_revisions(&store, a, b).unwrap();
    let results = comparison
        .sections
        .iter()
        .find(|s| s.section == "results")
        .unwrap();
    assert_eq!(results.change, SectionChange::Unchanged);
    assert!(results.diff.is_none());
}

#[test]
fn an_added_and_a_removed_section_are_all_added_and_all_removed() {
    let (_dir, path, store, project) = setup();
    let a = add(
        &path,
        project,
        "2026-01-01",
        json!({"problem": "x", "objectives": "o"}),
    );
    let b = add(
        &path,
        project,
        "2026-02-01",
        json!({"problem": "x", "methodology": "m"}),
    );
    keep(
        &store,
        a,
        &[("problem", "P."), ("objectives", "Goal one.\n\nGoal two.")],
    );
    keep(
        &store,
        b,
        &[("problem", "P."), ("methodology", "How it was done.")],
    );
    let comparison = compare_revisions(&store, a, b).unwrap();
    let get = |name: &str| {
        comparison
            .sections
            .iter()
            .find(|s| s.section == name)
            .unwrap()
    };
    assert_eq!(get("objectives").change, SectionChange::Removed);
    assert_eq!(
        get("objectives").diff.as_ref().unwrap().paragraphs_removed,
        2
    );
    assert_eq!(get("methodology").change, SectionChange::Added);
    assert_eq!(
        get("methodology").diff.as_ref().unwrap().added,
        ["How it was done."]
    );
}

#[test]
fn a_side_without_text_gives_no_diff() {
    let (_dir, path, store, project) = setup();
    let a = add(&path, project, "2026-01-01", json!({"problem": "x"}));
    let b = add(&path, project, "2026-02-01", json!({"problem": "y"}));
    // Only the newer revision has its text kept.
    keep(&store, b, &[("problem", "New.")]);
    let comparison = compare_revisions(&store, a, b).unwrap();
    let problem = &comparison.sections[0];
    assert_eq!(problem.change, SectionChange::Changed);
    assert!(problem.diff.is_none());
}

/// The chunker labels chunks and the fingerprint keys hashes; the comparison looks one up with the
/// other. This runs both on real documents so the two cannot drift apart unnoticed.
#[test]
fn the_labels_the_chunker_writes_match_the_keys_the_fingerprint_stores() {
    use research_evaluator_lib::config::indexing::index_revision;
    use research_evaluator_lib::config::revision_text::{read_chunks, section_texts};
    use research_evaluator_lib::config::vectors::VECTOR_DIMENSION;
    use research_evaluator_lib::embed::fake::FakeEmbedder;
    use research_evaluator_lib::parser::fingerprint::fingerprint;
    use research_evaluator_lib::parser::parse_document;

    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let (_dir, path, store, project) = setup();
    let embedder = FakeEmbedder::new(VECTOR_DIMENSION);
    let mut ids = Vec::new();
    for (file, at) in [
        ("thesis_en.docx", "2026-01-01"),
        ("tesis_es.docx", "2026-02-01"),
    ] {
        let document = parse_document(&fixtures.join(file)).unwrap();
        let print = fingerprint(&document);
        let id = add(
            &path,
            project,
            at,
            serde_json::to_value(&print.sections).unwrap(),
        );
        index_revision(&store, &embedder, id, &document).unwrap();
        // Every section the fingerprint keyed has text under that very key.
        let texts = section_texts(&store, id).unwrap();
        for key in print.sections.keys() {
            assert!(texts.contains_key(key), "{file}: no text under {key}");
        }
        assert!(!read_chunks(&store, id).unwrap().is_empty());
        ids.push(id);
    }
    let comparison = compare_revisions(&store, ids[0], ids[1]).unwrap();
    let changed: Vec<_> = comparison
        .sections
        .iter()
        .filter(|s| s.change == SectionChange::Changed)
        .collect();
    // The two documents are in different languages, so every section they share has changed.
    assert!(!changed.is_empty());
    for section in changed {
        let diff = section
            .diff
            .as_ref()
            .unwrap_or_else(|| panic!("{} has no diff", section.section));
        assert!(!diff.is_unchanged(), "{} shows no change", section.section);
    }
}
