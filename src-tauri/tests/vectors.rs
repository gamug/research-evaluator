//! The vector table in the same SQLite file: migration 005 and nearest-neighbour search per
//! revision (FR-028, adr-018).

use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::revision_text::{read_chunks, write_chunks, NewChunk};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::config::vectors::{
    nearest, put_vectors, vec_version, VECTOR_DIMENSION,
};
use research_evaluator_lib::embed::fake::FakeEmbedder;
use research_evaluator_lib::embed::onnx::MODEL_DIMENSION;
use research_evaluator_lib::embed::Embedder;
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

/// Stores `texts` as the chunks of `revision` with their vectors, and returns the chunk ids.
fn index(store: &Store, revision: i64, texts: &[&str]) -> Vec<i64> {
    let chunks: Vec<NewChunk> = texts
        .iter()
        .map(|text| NewChunk {
            section: "problem",
            text,
        })
        .collect();
    write_chunks(store, revision, &chunks).unwrap();
    let ids: Vec<i64> = read_chunks(store, revision)
        .unwrap()
        .iter()
        .map(|c| c.id)
        .collect();
    let embedder = FakeEmbedder::new(VECTOR_DIMENSION);
    let vectors = embedder
        .embed(&texts.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>())
        .unwrap();
    let items: Vec<(i64, Vec<f32>)> = ids.iter().copied().zip(vectors).collect();
    put_vectors(store, revision, &items).unwrap();
    ids
}

fn query(text: &str) -> Vec<f32> {
    FakeEmbedder::new(VECTOR_DIMENSION)
        .embed_query(text)
        .unwrap()
}

#[test]
fn the_extension_loads_when_the_store_opens() {
    let (_dir, _path, store, _project) = setup();
    let version = vec_version(&store).unwrap();
    assert!(version.starts_with('v'), "{version}");
    // The table the migration made is there and empty.
    assert_eq!(
        MODEL_DIMENSION, VECTOR_DIMENSION,
        "the table is sized for the model"
    );
}

#[test]
fn nearest_returns_the_closest_chunks_first() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let ids = index(
        &store,
        revision,
        &[
            "The sample was selected by stratified random sampling of students.",
            "Mitochondria produce most of the energy of the cell.",
            "Participants completed a reading comprehension test before and after.",
        ],
    );
    let found = nearest(
        &store,
        revision,
        &query("How was the sample of students selected?"),
        3,
    )
    .unwrap();
    assert_eq!(found.len(), 3);
    assert_eq!(found[0].chunk_id, ids[0]);
    // Closest first: distances never decrease.
    assert!(found
        .windows(2)
        .all(|pair| pair[0].distance <= pair[1].distance));
    // Asking for fewer returns fewer.
    assert_eq!(
        nearest(&store, revision, &query("sample students"), 1)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn search_is_limited_to_one_revision() {
    let (_dir, path, store, project) = setup();
    let first = add_revision(&path, project, "a");
    let second = add_revision(&path, project, "b");
    let first_ids = index(
        &store,
        first,
        &["The sample was drawn at random from the school."],
    );
    let second_ids = index(
        &store,
        second,
        &["The sample was drawn at random from the clinic."],
    );
    let from_first = nearest(&store, first, &query("sample drawn at random"), 5).unwrap();
    assert_eq!(
        from_first.iter().map(|n| n.chunk_id).collect::<Vec<_>>(),
        first_ids
    );
    let from_second = nearest(&store, second, &query("sample drawn at random"), 5).unwrap();
    assert_eq!(
        from_second.iter().map(|n| n.chunk_id).collect::<Vec<_>>(),
        second_ids
    );
    // A revision with no vectors finds nothing, and so does one that does not exist.
    let empty = add_revision(&path, project, "c");
    assert!(nearest(&store, empty, &query("sample"), 5)
        .unwrap()
        .is_empty());
    assert!(nearest(&store, 9999, &query("sample"), 5)
        .unwrap()
        .is_empty());
}

#[test]
fn a_vector_of_the_wrong_size_is_refused() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let ids = index(&store, revision, &["One chunk of text."]);
    let error = put_vectors(
        &store,
        revision,
        &[(ids[0] + 1, vec![0.5; VECTOR_DIMENSION - 1])],
    )
    .unwrap_err();
    assert!(error.contains("384"), "{error}");
    let error = nearest(&store, revision, &[1.0, 0.0], 3).unwrap_err();
    assert!(error.contains("384"), "{error}");
    // The refused vector left nothing behind.
    assert_eq!(
        nearest(&store, revision, &query("one chunk"), 10)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn migration_005_applies_once_on_an_existing_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    {
        // A database at version 4, as the previous release left it.
        let connection = Connection::open(&path).unwrap();
        for sql in [
            include_str!("../migrations/001_settings.sql"),
            include_str!("../migrations/002_evaluations.sql"),
            include_str!("../migrations/003_projects.sql"),
            include_str!("../migrations/004_revision_text.sql"),
        ] {
            connection.execute_batch(sql).unwrap();
        }
        connection.pragma_update(None, "user_version", 4).unwrap();
    }
    let version = |path: &std::path::Path| -> i32 {
        Connection::open(path)
            .unwrap()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(version(&path), 4);
    let store = Store::open(&path).unwrap();
    // Opening brings it to the latest version, which includes migration 005.
    assert_eq!(version(&path), 7);
    assert!(vec_version(&store).is_ok());
    drop(store);
    Store::open(&path).unwrap();
    assert_eq!(version(&path), 7);
}

#[test]
fn a_batch_with_one_bad_vector_stores_none_of_it() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    write_chunks(
        &store,
        revision,
        &[
            NewChunk {
                section: "problem",
                text: "first",
            },
            NewChunk {
                section: "problem",
                text: "second",
            },
        ],
    )
    .unwrap();
    let ids: Vec<i64> = read_chunks(&store, revision)
        .unwrap()
        .iter()
        .map(|c| c.id)
        .collect();
    let good = query("first");
    let result = put_vectors(
        &store,
        revision,
        &[(ids[0], good.clone()), (ids[1], vec![0.0; 3])],
    );
    assert!(result.is_err());
    assert!(nearest(&store, revision, &good, 10).unwrap().is_empty());
}

#[test]
fn a_chunk_that_gets_a_new_vector_keeps_one_row_with_the_new_vector() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let ids = index(&store, revision, &["the old text about sampling"]);
    let replacement = query("completely different words about mitochondria");
    put_vectors(&store, revision, &[(ids[0], replacement.clone())]).unwrap();
    let found = nearest(&store, revision, &replacement, 10).unwrap();
    assert_eq!(found.len(), 1, "still one row for the chunk");
    assert_eq!(found[0].chunk_id, ids[0]);
    assert!(
        found[0].distance < 1e-4,
        "the new vector is the one stored: {}",
        found[0].distance
    );
}

#[test]
fn k_of_zero_finds_nothing_and_a_large_k_finds_what_exists() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    index(&store, revision, &["one chunk", "another chunk"]);
    assert!(nearest(&store, revision, &query("chunk"), 0)
        .unwrap()
        .is_empty());
    assert_eq!(
        nearest(&store, revision, &query("chunk"), 500)
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn replacing_the_chunks_of_a_revision_removes_their_vectors() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    index(
        &store,
        revision,
        &["the old first chunk", "the old second chunk"],
    );
    // New chunks, with new ids: the old vectors must not stay behind pointing at nothing.
    write_chunks(
        &store,
        revision,
        &[NewChunk {
            section: "problem",
            text: "the new chunk",
        }],
    )
    .unwrap();
    assert!(nearest(&store, revision, &query("old chunk"), 10)
        .unwrap()
        .is_empty());
    let rows: i64 = Connection::open(&path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM chunk_vectors", [], |row| row.get(0))
        .unwrap();
    assert_eq!(rows, 0);
}
