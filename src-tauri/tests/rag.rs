//! Finding the excerpts of one revision that bear on a question (FR-029, adr-017). The embedder
//! is the deterministic fake; nothing here calls the language model.

use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::rag::{retrieve, retrieve_in_context, MAX_EXCERPTS};
use research_evaluator_lib::config::revision_text::{
    read_chunks, read_chunks_by_id, set_index_state, write_chunks, IndexState, NewChunk,
};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::config::vectors::{put_vectors, VECTOR_DIMENSION};
use research_evaluator_lib::embed::fake::FakeEmbedder;
use research_evaluator_lib::embed::onnx::OnnxEmbedder;
use research_evaluator_lib::embed::Embedder;
use rusqlite::Connection;

/// Stores the chunks of a revision with the vectors of any embedder and marks the index ready.
fn index_with(f: &Fixture, embedder: &dyn Embedder, revision: i64, chunks: &[(&str, &str)]) {
    let new: Vec<NewChunk> = chunks
        .iter()
        .map(|(section, text)| NewChunk { section, text })
        .collect();
    write_chunks(&f.store, revision, &new).unwrap();
    let ids: Vec<i64> = read_chunks(&f.store, revision)
        .unwrap()
        .iter()
        .map(|c| c.id)
        .collect();
    let texts: Vec<String> = chunks.iter().map(|(_, t)| (*t).to_owned()).collect();
    let vectors = embedder.embed(&texts).unwrap();
    put_vectors(
        &f.store,
        revision,
        &ids.into_iter().zip(vectors).collect::<Vec<_>>(),
    )
    .unwrap();
    set_index_state(
        &f.store,
        revision,
        IndexState::Ready,
        Some(embedder.model_id()),
        None,
    )
    .unwrap();
}

struct Fixture {
    _dir: tempfile::TempDir,
    path: std::path::PathBuf,
    store: Store,
    project: i64,
    embedder: FakeEmbedder,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    Fixture {
        _dir: dir,
        path,
        store,
        project,
        embedder: FakeEmbedder::new(VECTOR_DIMENSION),
    }
}

fn add_revision(f: &Fixture, hash: &str) -> i64 {
    let connection = Connection::open(&f.path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, content_hash, section_hashes, payload)
             VALUES (?1, ?2, '{}', '{}')",
            rusqlite::params![f.project, hash],
        )
        .unwrap();
    connection.last_insert_rowid()
}

/// Stores the chunks of a revision with their vectors and marks its index ready.
fn index(f: &Fixture, revision: i64, chunks: &[(&str, &str)]) {
    let new: Vec<NewChunk> = chunks
        .iter()
        .map(|(section, text)| NewChunk { section, text })
        .collect();
    write_chunks(&f.store, revision, &new).unwrap();
    let ids: Vec<i64> = read_chunks(&f.store, revision)
        .unwrap()
        .iter()
        .map(|c| c.id)
        .collect();
    let vectors = f
        .embedder
        .embed(
            &chunks
                .iter()
                .map(|(_, t)| (*t).to_owned())
                .collect::<Vec<_>>(),
        )
        .unwrap();
    put_vectors(
        &f.store,
        revision,
        &ids.into_iter().zip(vectors).collect::<Vec<_>>(),
    )
    .unwrap();
    set_index_state(
        &f.store,
        revision,
        IndexState::Ready,
        Some(f.embedder.model_id()),
        None,
    )
    .unwrap();
}

const SAMPLE: &str = "The sample was selected by stratified random sampling of students.";
const TEST: &str = "Participants completed a reading comprehension test before and after.";
const CELL: &str = "Mitochondria produce most of the energy of the cell.";

#[test]
fn the_nearest_chunks_of_that_revision_only_are_returned() {
    let f = fixture();
    let (mine, other) = (add_revision(&f, "a"), add_revision(&f, "b"));
    index(&f, mine, &[("methodology", SAMPLE), ("methodology", TEST)]);
    // Another revision holds an even closer chunk; it must not come back.
    index(
        &f,
        other,
        &[(
            "methodology",
            "How was the sample of students selected? By stratified random sampling.",
        )],
    );
    let found = retrieve(
        &f.store,
        &f.embedder,
        mine,
        "How was the sample of students selected?",
        5,
    )
    .unwrap();
    assert!(!found.is_empty());
    let mine_ids: Vec<i64> = read_chunks(&f.store, mine)
        .unwrap()
        .iter()
        .map(|c| c.id)
        .collect();
    assert!(found.iter().all(|e| mine_ids.contains(&e.chunk_id)));
    assert_eq!(found[0].text, SAMPLE);
}

#[test]
fn an_excerpt_carries_its_section_and_position() {
    let f = fixture();
    let revision = add_revision(&f, "a");
    index(
        &f,
        revision,
        &[
            ("problem", CELL),
            ("methodology", SAMPLE),
            ("methodology", TEST),
        ],
    );
    let found = retrieve(
        &f.store,
        &f.embedder,
        revision,
        "stratified random sampling students",
        3,
    )
    .unwrap();
    assert_eq!(found[0].section, "methodology");
    assert_eq!(found[0].ordinal, 1, "its position in the document");
    // Closest first: similarity never grows down the list.
    assert!(found
        .windows(2)
        .all(|pair| pair[0].similarity >= pair[1].similarity));
}

#[test]
fn a_question_with_no_close_chunk_returns_nothing() {
    let f = fixture();
    let revision = add_revision(&f, "a");
    index(
        &f,
        revision,
        &[("methodology", SAMPLE), ("methodology", TEST)],
    );
    let found = retrieve(
        &f.store,
        &f.embedder,
        revision,
        "Who won the football world cup in 2018?",
        5,
    )
    .unwrap();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_number_of_chunks_is_bounded_by_k() {
    let f = fixture();
    let revision = add_revision(&f, "a");
    let texts: Vec<String> = (0..8)
        .map(|n| format!("The sample of students number {n} was selected at random."))
        .collect();
    let chunks: Vec<(&str, &str)> = texts.iter().map(|t| ("methodology", t.as_str())).collect();
    index(&f, revision, &chunks);
    for k in [1, 3, 8] {
        let found = retrieve(
            &f.store,
            &f.embedder,
            revision,
            "How was the sample of students selected at random?",
            k,
        )
        .unwrap();
        assert_eq!(found.len(), k, "k = {k}");
    }
    assert!(
        retrieve(&f.store, &f.embedder, revision, "sample of students", 0)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_index_that_is_not_ready_is_refused_with_the_reason() {
    let f = fixture();
    let revision = add_revision(&f, "a");
    let ask = || retrieve(&f.store, &f.embedder, revision, "sample", 3).unwrap_err();
    // No index row: the text was never kept.
    assert!(ask().contains("not kept"), "{}", ask());
    for (state, error, expect) in [
        (IndexState::Pending, None, "waiting to be indexed"),
        (IndexState::Indexing, None, "still being indexed"),
        (
            IndexState::Failed,
            Some("The model file is missing."),
            "model file is missing",
        ),
    ] {
        set_index_state(&f.store, revision, state, None, error).unwrap();
        let message = ask();
        assert!(message.contains(expect), "{state:?}: {message}");
    }
}

#[test]
fn an_index_made_with_another_model_is_refused() {
    let f = fixture();
    let revision = add_revision(&f, "a");
    index(&f, revision, &[("methodology", SAMPLE)]);
    set_index_state(
        &f.store,
        revision,
        IndexState::Ready,
        Some("another-model"),
        None,
    )
    .unwrap();
    let message = retrieve(&f.store, &f.embedder, revision, "sample", 3).unwrap_err();
    assert!(message.contains("another model"), "{message}");
}

#[test]
fn an_empty_question_is_refused() {
    let f = fixture();
    let revision = add_revision(&f, "a");
    index(&f, revision, &[("methodology", SAMPLE)]);
    assert!(retrieve(&f.store, &f.embedder, revision, "   ", 3).is_err());
}

#[test]
fn a_revision_that_does_not_exist_is_refused() {
    let f = fixture();
    assert!(retrieve(&f.store, &f.embedder, 9999, "sample", 3).is_err());
}

/// The floor of the real model, checked against the real model: what a question about the
/// document finds, and what an unrelated one does not. Run with `cargo test -- --ignored`.
#[test]
#[ignore = "needs the model files from scripts/fetch-model.mjs"]
fn a_question_the_document_does_not_touch_finds_nothing() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join("models")
        .join("multilingual-e5-small");
    let embedder = OnnxEmbedder::load(&folder).unwrap();
    let f = fixture();
    let revision = add_revision(&f, "a");
    index_with(
        &f,
        &embedder,
        revision,
        &[
            ("methodology", "The sample was selected by stratified random sampling of 240 secondary school students from four public schools."),
            ("methodology", "Participants completed a reading comprehension test before and after the intervention, and scores were compared with a paired t-test."),
            ("results", "The results show a significant improvement in comprehension scores (p < 0.01) with a medium effect size."),
            ("literature_review", "Previous studies on reading instruction have focused mostly on primary education and rarely on adolescents."),
        ],
    );
    for question in [
        "How was the sample selected?",
        "What statistical test was used?",
        "Was the improvement significant?",
        "¿Cómo se seleccionó la muestra?",
    ] {
        let found = retrieve(&f.store, &embedder, revision, question, 3).unwrap();
        assert!(!found.is_empty(), "{question}");
    }
    for question in [
        "What is the capital of France?",
        "Who won the 2018 football world cup?",
        "How do I bake bread?",
    ] {
        let found = retrieve(&f.store, &embedder, revision, question, 3).unwrap();
        assert!(found.is_empty(), "{question}: {found:?}");
    }
}

#[test]
fn only_the_chunks_asked_for_are_read_and_only_from_that_revision() {
    let f = fixture();
    let (mine, other) = (add_revision(&f, "a"), add_revision(&f, "b"));
    index(
        &f,
        mine,
        &[
            ("problem", CELL),
            ("methodology", SAMPLE),
            ("methodology", TEST),
        ],
    );
    index(&f, other, &[("problem", CELL)]);
    let mine_chunks = read_chunks(&f.store, mine).unwrap();
    let foreign = read_chunks(&f.store, other).unwrap()[0].id;
    let wanted = [mine_chunks[2].id, mine_chunks[0].id, foreign, 99999];
    let got = read_chunks_by_id(&f.store, mine, &wanted).unwrap();
    // In reading order; the foreign and unknown ids are ignored.
    assert_eq!(
        got.iter().map(|c| c.id).collect::<Vec<_>>(),
        [mine_chunks[0].id, mine_chunks[2].id]
    );
    assert!(read_chunks_by_id(&f.store, mine, &[]).unwrap().is_empty());
}

#[test]
fn a_huge_k_is_capped_so_the_document_cannot_be_sent_whole() {
    let f = fixture();
    let revision = add_revision(&f, "a");
    let texts: Vec<String> = (0..MAX_EXCERPTS + 10)
        .map(|n| format!("The sample of students number {n} was selected at random."))
        .collect();
    let chunks: Vec<(&str, &str)> = texts.iter().map(|t| ("methodology", t.as_str())).collect();
    index(&f, revision, &chunks);
    let found = retrieve(
        &f.store,
        &f.embedder,
        revision,
        "How was the sample of students selected at random?",
        1_000_000,
    )
    .unwrap();
    assert_eq!(found.len(), MAX_EXCERPTS);
}

/// A follow-up with no words of its own finds what the question before it was about, with the
/// real model. Run with `cargo test -- --ignored`.
#[test]
#[ignore = "needs the model files from scripts/fetch-model.mjs"]
fn a_follow_up_finds_what_the_previous_question_was_about() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join("models")
        .join("multilingual-e5-small");
    let embedder = OnnxEmbedder::load(&folder).unwrap();
    let f = fixture();
    let revision = add_revision(&f, "a");
    index_with(
        &f,
        &embedder,
        revision,
        &[
            ("methodology", "The sample was selected by stratified random sampling of 240 secondary school students from four public schools."),
            ("methodology", "Participants completed a reading comprehension test before and after the intervention, and scores were compared with a paired t-test."),
            ("results", "The results show a significant improvement in comprehension scores (p < 0.01) with a medium effect size."),
        ],
    );
    let previous = "How was the sample selected?";
    // An unrelated question after it borrows nothing from it.
    for unrelated in [
        "Who won the 2018 football world cup?",
        "How do I bake bread?",
    ] {
        let found =
            retrieve_in_context(&f.store, &embedder, revision, unrelated, Some(previous), 3)
                .unwrap();
        assert!(found.is_empty(), "{unrelated}: {found:?}");
    }
    for follow_up in [
        "And why was it done that way?",
        "How many were there?",
        "Y por qué?",
    ] {
        let alone = retrieve(&f.store, &embedder, revision, follow_up, 3).unwrap();
        let joined =
            retrieve_in_context(&f.store, &embedder, revision, follow_up, Some(previous), 3)
                .unwrap();
        println!("{follow_up}: alone {} joined {}", alone.len(), joined.len());
        assert!(
            joined
                .iter()
                .any(|e| e.text.contains("stratified random sampling")),
            "{follow_up}: {joined:?}"
        );
    }
}
