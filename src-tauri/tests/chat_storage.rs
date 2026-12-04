//! The chat of each revision is kept with it (FR-030, adr-017): migration 007, reading it back,
//! clearing it, and deleting it with the revision. Nothing here calls the language model.

use research_evaluator_lib::config::chats::first_chat;
use research_evaluator_lib::config::projects::{
    clone_project, create_project, delete_project, delete_revision,
};
use research_evaluator_lib::config::rag::{
    chat_history, clear_chat, clear_chat_unless_asking, save_exchange, Answer, AskLock,
    ChatMessage, ChatRole,
};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

struct Fixture {
    _dir: tempfile::TempDir,
    path: std::path::PathBuf,
    store: Store,
    project: i64,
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
    }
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

fn answer(text: &str, sources: &[&str]) -> Answer {
    Answer {
        answer: text.to_owned(),
        sources: sources.iter().map(|s| (*s).to_owned()).collect(),
        excerpts_sent: sources.len(),
        saved: false,
    }
}

fn count(path: &std::path::Path) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM chat_messages", [], |r| r.get(0))
        .unwrap()
}

fn chats_of(path: &std::path::Path, revision: i64) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM chats WHERE revision_id = ?1",
            [revision],
            |r| r.get(0),
        )
        .unwrap()
}

fn version(path: &std::path::Path) -> i32 {
    Connection::open(path)
        .unwrap()
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

/// The test helpers speak of a revision; its messages live in its first chat.
fn say(store: &Store, revision: i64, question: &str, answer: &Answer) -> Result<(), String> {
    save_exchange(store, first_chat(store, revision)?, question, answer)
}

fn history(store: &Store, revision: i64) -> Result<Vec<ChatMessage>, String> {
    chat_history(store, first_chat(store, revision)?)
}

fn wipe(store: &Store, revision: i64) -> Result<usize, String> {
    clear_chat(store, first_chat(store, revision)?)
}

#[test]
fn an_exchange_is_stored_as_a_question_then_its_answer() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    say(
        &f.store,
        revision,
        "How was the sample selected?",
        &answer("By stratified sampling.", &["methodology", "results"]),
    )
    .unwrap();
    let history = history(&f.store, revision).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].role, ChatRole::User);
    assert_eq!(history[0].content, "How was the sample selected?");
    assert!(history[0].sources.is_empty());
    assert_eq!(history[1].role, ChatRole::Assistant);
    assert_eq!(history[1].content, "By stratified sampling.");
    assert_eq!(history[1].sources, ["methodology", "results"]);
    assert!(history[0].id < history[1].id);
    assert!(!history[0].created_at.is_empty());
}

#[test]
fn the_history_is_in_the_order_it_was_asked() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    for n in 0..4 {
        say(
            &f.store,
            revision,
            &format!("Q{n}"),
            &answer(&format!("A{n}"), &[]),
        )
        .unwrap();
    }
    let texts: Vec<String> = history(&f.store, revision)
        .unwrap()
        .into_iter()
        .map(|m| m.content)
        .collect();
    assert_eq!(texts, ["Q0", "A0", "Q1", "A1", "Q2", "A2", "Q3", "A3"]);
}

#[test]
fn history_is_per_revision() {
    let f = fixture();
    let (a, b) = (
        add_revision(&f.path, f.project, "a"),
        add_revision(&f.path, f.project, "b"),
    );
    say(&f.store, a, "About a", &answer("Answer a", &[])).unwrap();
    say(&f.store, b, "About b", &answer("Answer b", &[])).unwrap();
    let of = |revision| -> Vec<String> {
        history(&f.store, revision)
            .unwrap()
            .into_iter()
            .map(|m| m.content)
            .collect()
    };
    assert_eq!(of(a), ["About a", "Answer a"]);
    assert_eq!(of(b), ["About b", "Answer b"]);
}

#[test]
fn a_revision_with_no_chat_has_an_empty_history() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    assert!(history(&f.store, revision).unwrap().is_empty());
    // A chat that does not exist has no messages either.
    assert!(chat_history(&f.store, 9999).unwrap().is_empty());
}

#[test]
fn history_survives_a_restart() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    say(&f.store, revision, "Kept?", &answer("Kept.", &["problem"])).unwrap();
    let path = f.path.clone();
    drop(f.store);
    let reopened = Store::open(&path).unwrap();
    let history = history(&reopened, revision).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[1].sources, ["problem"]);
}

#[test]
fn text_with_quotes_newlines_and_accents_comes_back_as_it_went() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    let question = "¿Qué dice \"la muestra\"?\nSegunda línea — con 'comillas' y emoji 🙂";
    say(
        &f.store,
        revision,
        question,
        &answer("Respuesta: «ok»\n\nOtra línea.", &["conclusions"]),
    )
    .unwrap();
    let history = history(&f.store, revision).unwrap();
    assert_eq!(history[0].content, question);
    assert_eq!(history[1].content, "Respuesta: «ok»\n\nOtra línea.");
}

#[test]
fn clearing_removes_only_that_revisions_messages() {
    let f = fixture();
    let (a, b) = (
        add_revision(&f.path, f.project, "a"),
        add_revision(&f.path, f.project, "b"),
    );
    say(&f.store, a, "Qa", &answer("Aa", &[])).unwrap();
    say(&f.store, a, "Qa2", &answer("Aa2", &[])).unwrap();
    say(&f.store, b, "Qb", &answer("Ab", &[])).unwrap();
    assert_eq!(wipe(&f.store, a).unwrap(), 4);
    assert!(history(&f.store, a).unwrap().is_empty());
    assert_eq!(history(&f.store, b).unwrap().len(), 2);
    // Clearing an empty chat is not an error.
    assert_eq!(wipe(&f.store, a).unwrap(), 0);
}

#[test]
fn deleting_a_revision_deletes_its_chats_and_messages() {
    let f = fixture();
    let (a, b) = (
        add_revision(&f.path, f.project, "a"),
        add_revision(&f.path, f.project, "b"),
    );
    say(&f.store, a, "Qa", &answer("Aa", &[])).unwrap();
    say(&f.store, b, "Qb", &answer("Ab", &[])).unwrap();
    delete_revision(&f.store, a).unwrap();
    assert_eq!(
        count(&f.path),
        2,
        "only the other revision's messages are left"
    );
    assert_eq!(chats_of(&f.path, a), 0, "its chats went with it");
}

#[test]
fn deleting_the_project_removes_the_chats_of_its_revisions() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    say(&f.store, revision, "Q", &answer("A", &[])).unwrap();
    delete_project(&f.store, f.project).unwrap();
    assert_eq!(count(&f.path), 0);
}

#[test]
fn a_cloned_project_has_no_chats() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    say(&f.store, revision, "Q", &answer("A", &["problem"])).unwrap();
    let copy = clone_project(&f.store, f.project, "Copy").unwrap();
    assert_eq!(count(&f.path), 2, "the clone added no message");
    let chats: i64 = Connection::open(&f.path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM chats", [], |r| r.get(0))
        .unwrap();
    assert_eq!(chats, 1, "the clone added no chat");
    // The original keeps its own, and deleting the clone does not touch them.
    delete_project(&f.store, copy).unwrap();
    assert_eq!(history(&f.store, revision).unwrap().len(), 2);
}

#[test]
fn an_exchange_is_stored_whole_or_not_at_all() {
    let f = fixture();
    // No such chat: nothing is stored, so the answer must not be left alone.
    assert!(save_exchange(&f.store, 9999, "Q", &answer("A", &[])).is_err());
    assert_eq!(count(&f.path), 0);
}

#[test]
fn a_message_must_have_a_known_role() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    let connection = Connection::open(&f.path).unwrap();
    connection
        .pragma_update(None, "foreign_keys", true)
        .unwrap();
    let insert = |role: &str| {
        connection.execute(
            "INSERT INTO chat_messages (revision_id, role, content) VALUES (?1, ?2, 'x')",
            rusqlite::params![revision, role],
        )
    };
    assert!(insert("user").is_ok());
    assert!(insert("assistant").is_ok());
    assert!(insert("system").is_err());
}

#[test]
fn migration_007_applies_once_and_keeps_what_was_there() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    {
        // A database at version 6, as the previous release left it.
        Store::open_with_migrations(
            &path,
            &[
                (1, include_str!("../migrations/001_settings.sql")),
                (2, include_str!("../migrations/002_evaluations.sql")),
                (3, include_str!("../migrations/003_projects.sql")),
                (4, include_str!("../migrations/004_revision_text.sql")),
                (5, include_str!("../migrations/005_vectors.sql")),
                (6, include_str!("../migrations/006_comparison_reports.sql")),
            ],
        )
        .unwrap();
        Connection::open(&path)
            .unwrap()
            .execute("INSERT INTO projects (name) VALUES ('Thesis')", [])
            .unwrap();
    }
    assert_eq!(version(&path), 6);
    let revision = add_revision(&path, 1, "a");
    let store = Store::open(&path).unwrap();
    assert_eq!(version(&path), 9);
    assert_eq!(count(&path), 0);
    let kept: i64 = Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM revisions WHERE id = ?1",
            [revision],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(kept, 1);
    say(&store, revision, "Q", &answer("A", &[])).unwrap();
    drop(store);
    Store::open(&path).unwrap();
    assert_eq!(version(&path), 9);
    assert_eq!(count(&path), 2, "opening again did not apply it again");
}

#[test]
fn a_chat_is_not_cleared_while_a_question_about_it_is_being_answered() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    say(&f.store, revision, "Q", &answer("A", &[])).unwrap();
    let lock = AskLock::default();
    let asking = lock.acquire(revision).unwrap();
    // The answer to the question in flight would be stored after the clearing and appear again.
    let refused = clear_chat_unless_asking(&f.store, &lock, revision).unwrap_err();
    assert!(refused.contains("being answered"), "{refused}");
    assert_eq!(history(&f.store, revision).unwrap().len(), 2);
    drop(asking);
    assert_eq!(
        clear_chat_unless_asking(&f.store, &lock, revision).unwrap(),
        2
    );
    // Clearing took the claim only for as long as it ran.
    assert!(lock.acquire(revision).is_some());
}

#[test]
fn an_empty_question_or_answer_is_never_stored() {
    let f = fixture();
    let revision = add_revision(&f.path, f.project, "a");
    assert!(say(&f.store, revision, "   ", &answer("A", &[])).is_err());
    assert!(say(&f.store, revision, "Q", &answer("  ", &[])).is_err());
    assert_eq!(count(&f.path), 0);
    // What is stored has no stray spaces around it.
    say(&f.store, revision, "  Q  ", &answer("A", &[])).unwrap();
    assert_eq!(history(&f.store, revision).unwrap()[0].content, "Q");
}
