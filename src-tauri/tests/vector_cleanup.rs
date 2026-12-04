//! Deleting and cloning the text and vectors of revisions (FR-028, adr-018): the vector table is
//! a virtual table without foreign keys, so the code has to clean up and copy it itself.

use research_evaluator_lib::config::projects::{
    clone_project, create_project, delete_project, delete_revision, project_timeline,
};
use research_evaluator_lib::config::revision_text::{
    index_state, read_chunks, set_index_state, write_chunks, IndexState, NewChunk,
};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::config::vectors::{nearest, put_vectors, VECTOR_DIMENSION};
use research_evaluator_lib::embed::fake::FakeEmbedder;
use research_evaluator_lib::embed::Embedder;
use rusqlite::Connection;

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    (dir, path, store)
}

fn add_revision(path: &std::path::Path, project: i64, at: &str, hash: &str) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, created_at, content_hash, section_hashes, payload)
             VALUES (?1, ?2, ?3, '{}', '{}')",
            rusqlite::params![project, at, hash],
        )
        .unwrap();
    connection.last_insert_rowid()
}

/// Gives `revision` chunks with vectors and a ready index.
fn index(store: &Store, revision: i64, texts: &[&str]) {
    let chunks: Vec<NewChunk> = texts
        .iter()
        .map(|text| NewChunk {
            section: "problem",
            text,
        })
        .collect();
    write_chunks(store, revision, &chunks).unwrap();
    let embedder = FakeEmbedder::new(VECTOR_DIMENSION);
    let vectors = embedder
        .embed(&texts.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>())
        .unwrap();
    let items: Vec<(i64, Vec<f32>)> = read_chunks(store, revision)
        .unwrap()
        .iter()
        .map(|c| c.id)
        .zip(vectors)
        .collect();
    put_vectors(store, revision, &items).unwrap();
    set_index_state(store, revision, IndexState::Ready, Some("fake"), None).unwrap();
}

fn vector_rows(path: &std::path::Path) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM chunk_vectors", [], |row| row.get(0))
        .unwrap()
}

fn query(text: &str) -> Vec<f32> {
    FakeEmbedder::new(VECTOR_DIMENSION)
        .embed_query(text)
        .unwrap()
}

#[test]
fn deleting_a_revision_removes_its_vectors() {
    let (_dir, path, store) = setup();
    let project = create_project(&store, "Thesis").unwrap();
    let doomed = add_revision(&path, project, "2026-01-01T10:00:00Z", "a");
    let kept = add_revision(&path, project, "2026-02-01T10:00:00Z", "b");
    index(
        &store,
        doomed,
        &["the sample was random", "the test was short"],
    );
    index(&store, kept, &["the sample was stratified"]);
    assert_eq!(vector_rows(&path), 3);
    delete_revision(&store, doomed).unwrap();
    assert_eq!(
        vector_rows(&path),
        1,
        "only the kept revision's vector is left"
    );
    assert!(nearest(&store, doomed, &query("sample"), 5)
        .unwrap()
        .is_empty());
    assert_eq!(nearest(&store, kept, &query("sample"), 5).unwrap().len(), 1);
    // A revision saved before text was kept has no chunks or vectors and still deletes.
    let legacy = add_revision(&path, project, "2026-03-01T10:00:00Z", "c");
    delete_revision(&store, legacy).unwrap();
    assert_eq!(vector_rows(&path), 1);
}

#[test]
fn deleting_a_project_removes_all_its_vectors() {
    let (_dir, path, store) = setup();
    let doomed = create_project(&store, "Doomed").unwrap();
    let other = create_project(&store, "Other").unwrap();
    for (n, hash) in ["a", "b"].iter().enumerate() {
        let revision = add_revision(
            &path,
            doomed,
            &format!("2026-0{}-01T10:00:00Z", n + 1),
            hash,
        );
        index(&store, revision, &["one chunk", "two chunks"]);
    }
    let survivor = add_revision(&path, other, "2026-01-01T10:00:00Z", "a");
    index(&store, survivor, &["the other project"]);
    assert_eq!(vector_rows(&path), 5);
    delete_project(&store, doomed).unwrap();
    assert_eq!(vector_rows(&path), 1);
    assert_eq!(
        nearest(&store, survivor, &query("other project"), 5)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn a_clone_carries_chunks_vectors_and_state() {
    let (_dir, path, store) = setup();
    let source = create_project(&store, "Thesis").unwrap();
    let first = add_revision(&path, source, "2026-01-01T10:00:00Z", "a");
    let second = add_revision(&path, source, "2026-02-01T10:00:00Z", "b");
    index(
        &store,
        first,
        &["the sample was random", "the test was short"],
    );
    index(&store, second, &["a later draft changed the sample"]);
    set_index_state(
        &store,
        second,
        IndexState::Failed,
        Some("fake"),
        Some("disk full"),
    )
    .unwrap();

    let clone = clone_project(&store, source, "Thesis copy").unwrap();
    let copies: Vec<i64> = project_timeline(&store, Some(clone))
        .unwrap()
        .iter()
        .map(|p| p.revision_id)
        .collect();
    assert_eq!(copies.len(), 2);

    // The same text, sections and order, but new chunk ids.
    let original = read_chunks(&store, first).unwrap();
    let copied = read_chunks(&store, copies[0]).unwrap();
    assert_eq!(
        original
            .iter()
            .map(|c| (&c.section, &c.text, c.ordinal))
            .collect::<Vec<_>>(),
        copied
            .iter()
            .map(|c| (&c.section, &c.text, c.ordinal))
            .collect::<Vec<_>>()
    );
    assert!(original.iter().all(|o| copied.iter().all(|c| c.id != o.id)));
    // The state, with its model and error, is copied as it was.
    let state = index_state(&store, copies[1]).unwrap();
    assert_eq!(state.state, IndexState::Failed);
    assert_eq!(state.error.as_deref(), Some("disk full"));
    assert_eq!(
        index_state(&store, copies[0]).unwrap().state,
        IndexState::Ready
    );
    // The vectors answer in the clone as in the source, to the same chunk text.
    let in_clone = nearest(&store, copies[0], &query("the sample was random"), 1).unwrap();
    let in_source = nearest(&store, first, &query("the sample was random"), 1).unwrap();
    assert!((in_clone[0].distance - in_source[0].distance).abs() < 1e-6);
    let text_of = |revision: i64, id: i64| {
        read_chunks(&store, revision)
            .unwrap()
            .into_iter()
            .find(|c| c.id == id)
            .unwrap()
            .text
    };
    assert_eq!(
        text_of(copies[0], in_clone[0].chunk_id),
        text_of(first, in_source[0].chunk_id)
    );
    assert_eq!(vector_rows(&path), 6, "three chunks, copied once");

    // The copy is independent: deleting the clone leaves the source's vectors.
    delete_project(&store, clone).unwrap();
    assert_eq!(vector_rows(&path), 3);
    assert_eq!(
        nearest(&store, first, &query("sample"), 5).unwrap().len(),
        2
    );
}

#[test]
fn a_clone_does_not_copy_an_unfinished_index() {
    let (_dir, path, store) = setup();
    let source = create_project(&store, "Thesis").unwrap();
    let revision = add_revision(&path, source, "2026-01-01T10:00:00Z", "a");
    // Queued but not done: there are no chunks yet, and the job belongs to the source.
    set_index_state(&store, revision, IndexState::Pending, Some("fake"), None).unwrap();
    let clone = clone_project(&store, source, "Thesis copy").unwrap();
    let copy = project_timeline(&store, Some(clone)).unwrap()[0].revision_id;
    assert_eq!(index_state(&store, copy).unwrap().state, IndexState::None);
    assert!(read_chunks(&store, copy).unwrap().is_empty());
}

/// A project with one indexed revision of two chunks, in a new database.
fn seeded() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let (dir, path, store) = setup();
    let source = create_project(&store, "Thesis").unwrap();
    let revision = add_revision(&path, source, "2026-01-01T10:00:00Z", "a");
    index(&store, revision, &["one chunk", "another chunk"]);
    (dir, path, store, source)
}

#[test]
fn a_failed_clone_leaves_no_vectors_behind() {
    // First, the probe: the same clone without a failure copies the two vectors, so the failing
    // run below really did copy them before it failed.
    let (_probe_dir, probe_path, probe_store, probe_source) = seeded();
    clone_project(&probe_store, probe_source, "Thesis copy").unwrap();
    assert_eq!(
        vector_rows(&probe_path),
        4,
        "the clone copies chunks and vectors"
    );

    let (_dir, path, store, source) = seeded();
    // Only the last step of the copy (the index row) fails, after chunks and vectors were copied.
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER stop_index BEFORE INSERT ON revision_index
             WHEN (SELECT COUNT(*) FROM projects) > 1
             BEGIN SELECT RAISE(ABORT, 'disk full'); END;",
        )
        .unwrap();
    assert!(clone_project(&store, source, "Thesis copy").is_err());
    assert_eq!(vector_rows(&path), 2, "only the source's vectors remain");
    let chunk_rows: i64 = Connection::open(&path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM revision_chunks", [], |row| row.get(0))
        .unwrap();
    assert_eq!(chunk_rows, 2);
    assert_eq!(project_timeline(&store, Some(source)).unwrap().len(), 1);
}

#[test]
fn deleting_a_project_with_many_revisions_removes_every_vector() {
    let (_dir, path, store) = setup();
    let doomed = create_project(&store, "Doomed").unwrap();
    let other = create_project(&store, "Other").unwrap();
    for (n, hash) in ["a", "b", "c"].iter().enumerate() {
        let revision = add_revision(
            &path,
            doomed,
            &format!("2026-0{}-01T10:00:00Z", n + 1),
            hash,
        );
        index(
            &store,
            revision,
            &["chunk one", "chunk two", "chunk three", "chunk four"],
        );
    }
    let survivor = add_revision(&path, other, "2026-01-01T10:00:00Z", "a");
    index(
        &store,
        survivor,
        &["chunk one", "chunk two", "chunk three", "chunk four"],
    );
    assert_eq!(vector_rows(&path), 16);
    delete_project(&store, doomed).unwrap();
    assert_eq!(vector_rows(&path), 4);
    assert_eq!(
        nearest(&store, survivor, &query("chunk"), 10)
            .unwrap()
            .len(),
        4
    );
}
