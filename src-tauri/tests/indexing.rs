//! Indexing a revision: chunk, embed, store (FR-028, adr-017, adr-018).

use research_evaluator_lib::config::indexing::index_revision;
use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::revision_text::{index_state, read_chunks, IndexState};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::config::vectors::{nearest, VECTOR_DIMENSION};
use research_evaluator_lib::embed::fake::FakeEmbedder;
use research_evaluator_lib::embed::{EmbedError, Embedder};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use rusqlite::Connection;

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    (dir, path, store, project)
}

fn add_revision(path: &std::path::Path, project: i64, hash: &str) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, content_hash, section_hashes, payload)
             VALUES (?1, ?2, '{}', '{}')",
            rusqlite::params![project, hash],
        )
        .unwrap();
    connection.last_insert_rowid()
}

fn document(problem: &str, methodology: &str) -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.sections = vec![
        Section {
            kind: SectionKind::Problem,
            title: "Problem".to_owned(),
            text: problem.to_owned(),
        },
        Section {
            kind: SectionKind::Methodology,
            title: "Method".to_owned(),
            text: methodology.to_owned(),
        },
    ];
    document.preamble = vec!["An abstract before any heading.".to_owned()];
    document
}

fn count(path: &std::path::Path, table: &str) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

/// Fails every call, as a missing or broken model would.
struct BrokenEmbedder;

impl Embedder for BrokenEmbedder {
    fn dimension(&self) -> usize {
        VECTOR_DIMENSION
    }
    fn model_id(&self) -> &str {
        "broken"
    }
    fn embed(&self, _texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
        Err(EmbedError(
            "The embedding model failed: out of memory".to_owned(),
        ))
    }
}

/// Deletes the revision while the embedder is working, as the user could.
struct DeletesTheRevision {
    path: std::path::PathBuf,
    revision: i64,
    inner: FakeEmbedder,
}

impl Embedder for DeletesTheRevision {
    fn dimension(&self) -> usize {
        self.inner.dimension()
    }
    fn model_id(&self) -> &str {
        self.inner.model_id()
    }
    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
        let connection = Connection::open(&self.path).unwrap();
        connection
            .pragma_update(None, "foreign_keys", true)
            .unwrap();
        connection
            .execute("DELETE FROM revisions WHERE id = ?1", [self.revision])
            .unwrap();
        self.inner.embed(texts)
    }
}

#[test]
fn a_ready_index_has_a_vector_for_every_chunk() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let embedder = FakeEmbedder::new(VECTOR_DIMENSION);
    let doc = document(
        "The study asks how reading improves.\nIt matters for schools.",
        "We sampled 400 students.",
    );
    index_revision(&store, &embedder, revision, &doc).unwrap();

    let record = index_state(&store, revision).unwrap();
    assert_eq!(record.state, IndexState::Ready);
    assert_eq!(record.model.as_deref(), Some("fake-384"));
    assert_eq!(record.error, None);

    let chunks = read_chunks(&store, revision).unwrap();
    let sections: Vec<&str> = chunks.iter().map(|c| c.section.as_str()).collect();
    assert_eq!(sections, ["preamble", "problem", "methodology"]);
    let query = embedder.embed_query("sampled students").unwrap();
    let found = nearest(&store, revision, &query, 50).unwrap();
    let mut found_ids: Vec<i64> = found.iter().map(|n| n.chunk_id).collect();
    let mut chunk_ids: Vec<i64> = chunks.iter().map(|c| c.id).collect();
    found_ids.sort_unstable();
    chunk_ids.sort_unstable();
    assert_eq!(found_ids, chunk_ids, "one vector per chunk");
    // The best match for the question is the methodology chunk.
    let best = chunks.iter().find(|c| c.id == found[0].chunk_id).unwrap();
    assert_eq!(best.section, "methodology");
}

#[test]
fn an_embedder_failure_leaves_no_partial_rows_and_marks_failed() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let error = index_revision(
        &store,
        &BrokenEmbedder,
        revision,
        &document("Some text.", "More."),
    )
    .unwrap_err();
    assert!(error.contains("out of memory"), "{error}");
    assert_eq!(count(&path, "revision_chunks"), 0);
    assert_eq!(count(&path, "chunk_vectors"), 0);
    let record = index_state(&store, revision).unwrap();
    assert_eq!(record.state, IndexState::Failed);
    assert!(record.error.unwrap().contains("out of memory"));
}

#[test]
fn a_failed_re_index_keeps_the_text_that_was_already_stored() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let embedder = FakeEmbedder::new(VECTOR_DIMENSION);
    index_revision(
        &store,
        &embedder,
        revision,
        &document("Old text.", "Old method."),
    )
    .unwrap();
    let before = read_chunks(&store, revision).unwrap();
    assert!(index_revision(&store, &BrokenEmbedder, revision, &document("New.", "New.")).is_err());
    assert_eq!(read_chunks(&store, revision).unwrap(), before);
    assert_eq!(count(&path, "chunk_vectors"), before.len() as i64);
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Failed
    );
}

#[test]
fn indexing_again_replaces_the_old_chunks() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let embedder = FakeEmbedder::new(VECTOR_DIMENSION);
    index_revision(
        &store,
        &embedder,
        revision,
        &document("First draft.", "First method."),
    )
    .unwrap();
    index_revision(
        &store,
        &embedder,
        revision,
        &document("Second draft.", "Second method."),
    )
    .unwrap();
    let texts: Vec<String> = read_chunks(&store, revision)
        .unwrap()
        .into_iter()
        .map(|c| c.text)
        .collect();
    assert_eq!(
        texts,
        [
            "An abstract before any heading.",
            "Second draft.",
            "Second method."
        ]
    );
    // No vector of the first run is left behind, and every chunk has exactly one.
    assert_eq!(count(&path, "chunk_vectors"), 3);
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Ready
    );
}

#[test]
fn a_document_with_no_text_is_ready_with_no_chunks() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let embedder = FakeEmbedder::new(VECTOR_DIMENSION);
    index_revision(&store, &embedder, revision, &Document::new(FileKind::Pdf)).unwrap();
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Ready
    );
    assert_eq!(count(&path, "revision_chunks"), 0);
}

#[test]
fn an_embedder_of_the_wrong_size_is_refused_before_any_work() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let error = index_revision(
        &store,
        &FakeEmbedder::new(16),
        revision,
        &document("A.", "B."),
    )
    .unwrap_err();
    assert!(error.contains("384"), "{error}");
    assert_eq!(count(&path, "revision_chunks"), 0);
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Failed
    );
}

#[test]
fn a_revision_deleted_while_indexing_leaves_no_rows() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let embedder = DeletesTheRevision {
        path: path.clone(),
        revision,
        inner: FakeEmbedder::new(VECTOR_DIMENSION),
    };
    assert!(index_revision(&store, &embedder, revision, &document("Text.", "Method.")).is_err());
    assert_eq!(count(&path, "revisions"), 0);
    assert_eq!(count(&path, "revision_chunks"), 0);
    assert_eq!(count(&path, "chunk_vectors"), 0);
    assert_eq!(count(&path, "revision_index"), 0);
}

#[test]
fn indexing_makes_no_llm_call() {
    // The function has no provider argument, and the module does not reach the language model
    // or the network.
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/config/indexing.rs"),
    )
    .unwrap();
    for forbidden in ["llm", "provider", "reqwest", "deepseek"] {
        assert!(
            !source.to_lowercase().contains(forbidden),
            "indexing.rs mentions {forbidden}"
        );
    }
}

/// Claims the right size but answers wrongly: too few vectors, or vectors of another size.
struct Misbehaving {
    wrong_count: bool,
}

impl Embedder for Misbehaving {
    fn dimension(&self) -> usize {
        VECTOR_DIMENSION
    }
    fn model_id(&self) -> &str {
        "misbehaving"
    }
    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
        if self.wrong_count {
            Ok(vec![
                vec![0.5; VECTOR_DIMENSION];
                texts.len().saturating_sub(1)
            ])
        } else {
            Ok(vec![vec![0.5; 3]; texts.len()])
        }
    }
}

#[test]
fn an_embedder_that_answers_wrongly_leaves_no_rows_and_marks_failed() {
    for wrong_count in [true, false] {
        let (_dir, path, store, project) = setup();
        let revision = add_revision(&path, project, "a");
        let result = index_revision(
            &store,
            &Misbehaving { wrong_count },
            revision,
            &document("Some text.", "More text."),
        );
        let message = result.unwrap_err();
        assert!(
            message.contains("wrong number") || message.contains("384"),
            "{message}"
        );
        assert_eq!(count(&path, "revision_chunks"), 0);
        assert_eq!(count(&path, "chunk_vectors"), 0);
        assert_eq!(
            index_state(&store, revision).unwrap().state,
            IndexState::Failed
        );
    }
}
