//! Finding the excerpts of one revision that bear on a question (FR-029, adr-017). The question
//! is embedded on this computer and compared with the vectors of that revision's chunks; nothing
//! here calls the language model, so nothing leaves the machine.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::chats::first_chat;
use super::index_worker::EmbedderLoader;
use super::revision_text::{index_state, read_chunks_by_id, IndexState};
use super::store::Store;
use super::vectors::nearest;
use crate::embed::{EmbedError, Embedder};
use crate::llm::{CompletionRequest, LlmProvider};
use crate::skill::cost::tokens;
use crate::skill::retry::{with_retries_after, StepError};
use crate::skill::schema::{split_version, Prompt, SchemaError};

/// The most excerpts ever returned, whatever `k` is asked: a question is answered from a few
/// excerpts, and a larger number would only be a way to send the whole document.
pub const MAX_EXCERPTS: usize = 20;

/// A chunk of a revision that bears on a question.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Excerpt {
    pub chunk_id: i64,
    /// The section label the chunk was stored under, such as `methodology`.
    pub section: String,
    /// The chunk's position in the document, from 0.
    pub ordinal: i64,
    pub text: String,
    /// The cosine similarity to the question: 1 is identical.
    pub similarity: f32,
}

/// Why a revision cannot be asked about yet, in a sentence for the person.
fn not_ready(revision_id: i64, store: &Store, model: &str) -> Result<(), String> {
    let record = index_state(store, revision_id)?;
    match record.state {
        IndexState::Ready => match record.model.as_deref() {
            Some(made_with) if made_with != model => Err(
                "This revision was indexed with another model, so it cannot be searched until it \
                 is indexed again."
                    .to_owned(),
            ),
            _ => Ok(()),
        },
        IndexState::None => {
            Err("The text of this revision was not kept, so it cannot be asked about.".to_owned())
        }
        IndexState::Pending => {
            Err("This revision is waiting to be indexed. Try again in a moment.".to_owned())
        }
        IndexState::Indexing => {
            Err("This revision is still being indexed. Try again in a moment.".to_owned())
        }
        IndexState::Failed => Err(format!(
            "The indexing of this revision failed: {}",
            record.error.as_deref().unwrap_or("no reason was recorded.")
        )),
    }
}

/// The at most `k` chunks (and never more than [`MAX_EXCERPTS`]) of `revision_id` closest to `question`, closest first, leaving out those
/// below the embedder's similarity floor. An empty list means the document has nothing on the
/// question. Refused, with the reason, when the revision's index is not ready.
pub fn retrieve(
    store: &Store,
    embedder: &dyn Embedder,
    revision_id: i64,
    question: &str,
    k: usize,
) -> Result<Vec<Excerpt>, String> {
    retrieve_above(
        store,
        embedder,
        revision_id,
        question,
        k,
        embedder.min_similarity(),
    )
}

/// [`retrieve`] with the similarity floor given.
fn retrieve_above(
    store: &Store,
    embedder: &dyn Embedder,
    revision_id: i64,
    question: &str,
    k: usize,
    floor: f32,
) -> Result<Vec<Excerpt>, String> {
    let question = question.trim();
    if question.is_empty() {
        return Err("Write a question first.".to_owned());
    }
    not_ready(revision_id, store, embedder.model_id())?;
    let k = k.min(MAX_EXCERPTS);
    if k == 0 {
        return Ok(vec![]);
    }
    let vector = embedder.embed_query(question).map_err(|e| e.to_string())?;
    // The table gives a cosine distance: 0 is identical. Closest first.
    let close: Vec<(i64, f32)> = nearest(store, revision_id, &vector, k)?
        .into_iter()
        .map(|n| (n.chunk_id, 1.0 - n.distance))
        .filter(|(_, similarity)| *similarity >= floor)
        .collect();
    // Only the chunks found are read, not the whole document.
    let ids: Vec<i64> = close.iter().map(|(id, _)| *id).collect();
    let chunks = read_chunks_by_id(store, revision_id, &ids)?;
    Ok(close
        .into_iter()
        .filter_map(|(id, similarity)| {
            chunks.iter().find(|c| c.id == id).map(|chunk| Excerpt {
                chunk_id: chunk.id,
                section: chunk.section.clone(),
                ordinal: chunk.ordinal,
                text: chunk.text.clone(),
                similarity,
            })
        })
        .collect())
}

/// How many excerpts a question is answered from.
pub const ASK_EXCERPTS: usize = 6;

/// The longest question, in characters. It travels to the provider, so it is bounded too.
pub const MAX_QUESTION_CHARS: usize = 2_000;

/// How many earlier exchanges a follow-up question is sent with.
pub const HISTORY_EXCHANGES: usize = 3;

/// The most tokens (estimated, as the costs are) the earlier exchanges may take together. Older
/// exchanges are left out first.
pub const HISTORY_BUDGET_TOKENS: u64 = 1_500;

/// What a question with no relevant excerpt is answered with, here, with no call.
pub const NOT_FOUND: &str = "The document does not answer this.";

/// Starts the refusal given when the excerpts would be sent and the person has not confirmed.
pub const CONFIRMATION_REQUIRED: &str = "Confirmation is required";

/// How many times an answer is tried: once, and once more after an answer in the wrong format.
pub const ATTEMPTS: u32 = 2;

/// The answer to a question, and the sections it came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Answer {
    pub answer: String,
    /// The labels of the sections of the excerpts the answer used, in the order the excerpts were
    /// sent, without repeats. Empty for an answer that used none.
    pub sources: Vec<String>,
    /// How many excerpts were sent to the provider: 0 when the answer was given here.
    pub excerpts_sent: usize,
    /// Whether the question and this answer were stored in the revision's chat. False when they
    /// could not be (the answer was paid for, so it is still returned).
    pub saved: bool,
}

/// An earlier question of the chat and the answer it got.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Exchange {
    pub question: String,
    pub answer: String,
}

/// What the chat so far gives to the next question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatContext {
    /// The last exchanges that fit the budget, oldest first. Sent with the question.
    pub recent: Vec<Exchange>,
    /// The last question asked, whether or not its exchange fits the budget: it helps find the
    /// excerpts a follow-up refers to.
    pub previous_question: Option<String>,
}

/// The exchanges of a chat, each a question with the answer stored after it. A question the
/// document did not answer is left out: it says nothing about the document, and a follow-up to it
/// would have nothing to refer to.
fn exchanges(messages: &[ChatMessage]) -> Vec<Exchange> {
    messages
        .windows(2)
        .filter(|pair| {
            pair[0].role == ChatRole::User
                && pair[1].role == ChatRole::Assistant
                && pair[1].content != NOT_FOUND
        })
        .map(|pair| Exchange {
            question: pair[0].content.clone(),
            answer: pair[1].content.clone(),
        })
        .collect()
}

/// The context the stored chat of a revision gives to a new question: the last
/// [`HISTORY_EXCHANGES`] exchanges, with the oldest dropped until they fit
/// [`HISTORY_BUDGET_TOKENS`] (an exchange that alone is over it is left out too).
pub fn chat_context(store: &Store, chat_id: i64) -> Result<ChatContext, String> {
    let all = exchanges(&chat_history(store, chat_id)?);
    let previous_question = all.last().map(|e| e.question.clone());
    let mut recent: Vec<Exchange> = all
        .into_iter()
        .rev()
        .take(HISTORY_EXCHANGES)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let size = |items: &[Exchange]| -> u64 {
        tokens(
            items
                .iter()
                .map(|e| e.question.chars().count() + e.answer.chars().count())
                .sum(),
        )
    };
    while !recent.is_empty() && size(&recent) > HISTORY_BUDGET_TOKENS {
        recent.remove(0);
    }
    Ok(ChatContext {
        recent,
        previous_question,
    })
}

/// [`retrieve`] for a question in a conversation. A follow-up such as "and why that way?" has
/// little of its own to match, so the search is made twice: for the question alone, and for the
/// question joined with the last question. The excerpts the question finds on its own come first,
/// then those only the joined search found with a higher similarity (see [`Embedder::min_follow_up_similarity`]), up to `k`. (Measured with the real model: a generic
/// follow-up matched one wrong chunk alone, and the right one only when joined.)
pub fn retrieve_in_context(
    store: &Store,
    embedder: &dyn Embedder,
    revision_id: i64,
    question: &str,
    previous_question: Option<&str>,
    k: usize,
) -> Result<Vec<Excerpt>, String> {
    let mut found = retrieve(store, embedder, revision_id, question, k)?;
    let Some(previous) = previous_question else {
        return Ok(found);
    };
    let joined = format!(
        "{}
{}",
        previous.trim(),
        question.trim()
    );
    let floor = embedder.min_follow_up_similarity();
    for excerpt in retrieve_above(store, embedder, revision_id, &joined, k, floor)? {
        if found.len() >= k.min(MAX_EXCERPTS) {
            break;
        }
        if !found.iter().any(|known| known.chunk_id == excerpt.chunk_id) {
            found.push(excerpt);
        }
    }
    Ok(found)
}

/// What the model returns.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelAnswer {
    answer: String,
    sections: Vec<String>,
}

/// The prompt, compiled into the application.
pub fn load_prompt() -> Prompt {
    split_version(include_str!(
        "../../../skills/research-evaluator/prompts/ask-revision.md"
    ))
}

/// The instructions. They carry neither the question nor any text of the document.
pub fn system_prompt() -> String {
    load_prompt().body
}

/// What the user message carries: the question and the excerpts, as data.
fn payload(question: &str, history: &[Exchange], excerpts: &[Excerpt]) -> serde_json::Value {
    let mut payload = json!({
        "task": "ask_revision",
        "question": question,
        "excerpts": excerpts
            .iter()
            .map(|e| json!({ "section": e.section, "position": e.ordinal, "text": e.text }))
            .collect::<Vec<_>>(),
    });
    // Present only when there are earlier turns, so a first question sends only itself.
    if !history.is_empty() {
        payload["history"] = json!(history);
    }
    payload
}

/// Parses a model answer: one JSON object with a non-blank answer and the sections it used. The
/// sections are kept only if they were among the excerpts sent, once each, in the order sent.
fn parse_answer(json: &str, excerpts: &[Excerpt]) -> Result<(String, Vec<String>), SchemaError> {
    let parsed: ModelAnswer = serde_json::from_str(json.trim()).map_err(|error| {
        SchemaError::Invalid(
            match error.classify() {
                serde_json::error::Category::Syntax => "not valid JSON",
                serde_json::error::Category::Eof => "cut short",
                serde_json::error::Category::Data => "wrong fields or types",
                serde_json::error::Category::Io => "unreadable",
            }
            .to_owned(),
        )
    })?;
    if parsed.answer.trim().is_empty() {
        return Err(SchemaError::Invalid("no answer".to_owned()));
    }
    let named: HashSet<&str> = parsed.sections.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    let sources = excerpts
        .iter()
        .filter(|e| named.contains(e.section.as_str()) && seen.insert(e.section.as_str()))
        .map(|e| e.section.clone())
        .collect();
    Ok((parsed.answer.trim().to_owned(), sources))
}

/// Answers a question from excerpts already found. With none, the answer is [`NOT_FOUND`], made
/// here with no call and no confirmation. Otherwise the excerpts and the question go to the
/// provider, but only when `confirmed`. The provider reads the API key itself.
pub async fn answer_question<P: LlmProvider>(
    provider: &P,
    question: &str,
    history: &[Exchange],
    excerpts: &[Excerpt],
    confirmed: bool,
    base_delay: Duration,
) -> Result<Answer, String> {
    if excerpts.is_empty() {
        return Ok(Answer {
            answer: NOT_FOUND.to_owned(),
            sources: vec![],
            excerpts_sent: 0,
            saved: false,
        });
    }
    if !confirmed {
        return Err(format!(
            "{CONFIRMATION_REQUIRED}: answering sends {} excerpt{} of the revision and your \
             question to DeepSeek.",
            excerpts.len(),
            if excerpts.len() == 1 { "" } else { "s" }
        ));
    }
    let request = CompletionRequest {
        system: system_prompt(),
        user: payload(question.trim(), history, excerpts).to_string(),
    };
    let (answer, sources) = with_retries_after(ATTEMPTS, base_delay, || async {
        let reply = provider.complete(&request).await.map_err(StepError::Llm)?;
        parse_answer(&reply, excerpts).map_err(StepError::Schema)
    })
    .await
    .map_err(|error| error.to_string())?;
    Ok(Answer {
        answer,
        sources,
        excerpts_sent: excerpts.len(),
        saved: false,
    })
}

/// Checks the question before anything is embedded or sent.
pub fn check_question(question: &str) -> Result<(), String> {
    if question.trim().chars().count() > MAX_QUESTION_CHARS {
        return Err(format!(
            "The question is too long: keep it under {MAX_QUESTION_CHARS} characters."
        ));
    }
    Ok(())
}

/// Answers a question about a revision: finds the excerpts that bear on it, and answers from
/// those only (see [`answer_question`]). The embedding runs on the calling thread; the
/// application runs [`retrieve`] on a blocking thread and calls [`answer_question`] itself.
pub async fn ask_revision<P: LlmProvider>(
    store: &Store,
    embedder: &dyn Embedder,
    provider: &P,
    revision_id: i64,
    question: &str,
    confirmed: bool,
    base_delay: Duration,
) -> Result<Answer, String> {
    check_question(question)?;
    let context = chat_context(store, first_chat(store, revision_id)?)?;
    let excerpts = retrieve_in_context(
        store,
        embedder,
        revision_id,
        question,
        context.previous_question.as_deref(),
        ASK_EXCERPTS,
    )?;
    let answer = answer_question(
        provider,
        question,
        &context.recent,
        &excerpts,
        confirmed,
        base_delay,
    )
    .await?;
    Ok(keep_exchange(store, revision_id, question, answer))
}

/// Stores the exchange in the revision's chat and marks the answer as saved. A failure to store
/// does not take the answer away: it was paid for, and the window is told it was not saved.
pub fn keep_exchange(
    store: &Store,
    revision_id: i64,
    question: &str,
    mut answer: Answer,
) -> Answer {
    answer.saved = first_chat(store, revision_id)
        .and_then(|chat_id| save_exchange(store, chat_id, question.trim(), &answer))
        .is_ok();
    answer
}

/// The embedding model for questions, loaded the first time it is needed and kept. The indexing
/// worker loads its own copy for the documents; a question loads this one, so asking never waits
/// behind an index being built.
pub struct QueryEmbedder {
    loader: Mutex<EmbedderLoader>,
    loaded: Mutex<Option<Arc<dyn Embedder>>>,
}

impl QueryEmbedder {
    pub fn new(loader: EmbedderLoader) -> Self {
        Self {
            loader: Mutex::new(loader),
            loaded: Mutex::new(None),
        }
    }

    /// The embedder, loading it on the first call. A failed load is tried again next time.
    pub fn get(&self) -> Result<Arc<dyn Embedder>, EmbedError> {
        let mut loaded = self.loaded.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(embedder) = loaded.as_ref() {
            return Ok(Arc::clone(embedder));
        }
        let mut loader = self.loader.lock().unwrap_or_else(|p| p.into_inner());
        let embedder = (*loader)()?;
        *loaded = Some(Arc::clone(&embedder));
        Ok(embedder)
    }
}

/// Remembers which revisions have a question on its way to the provider, so a double click does
/// not pay twice.
#[derive(Default)]
pub struct AskLock {
    asking: Mutex<HashSet<i64>>,
}

/// Holds a revision in an [`AskLock`] until it is dropped.
pub struct AskGuard<'a> {
    lock: &'a AskLock,
    revision_id: i64,
}

impl AskLock {
    /// Takes the revision, or `None` when a question about it is already being answered.
    pub fn acquire(&self, revision_id: i64) -> Option<AskGuard<'_>> {
        let mut asking = self.asking.lock().unwrap_or_else(|p| p.into_inner());
        // `then`, not `then_some`: a guard built for a taken revision would release the other
        // holder's claim when dropped.
        asking.insert(revision_id).then(|| AskGuard {
            lock: self,
            revision_id,
        })
    }
}

impl Drop for AskGuard<'_> {
    fn drop(&mut self) {
        self.lock
            .asking
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(&self.revision_id);
    }
}

/// Who wrote a message of the chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatRole {
    User,
    Assistant,
}

impl ChatRole {
    fn as_str(self) -> &'static str {
        match self {
            ChatRole::User => "user",
            ChatRole::Assistant => "assistant",
        }
    }
}

/// One message of a chat of a revision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatMessage {
    pub id: i64,
    pub chat_id: i64,
    /// The earlier message of the same chat this one quotes, if any.
    pub reply_to_id: Option<i64>,
    pub role: ChatRole,
    pub content: String,
    /// The labels of the sections an answer used; empty for a question.
    pub sources: Vec<String>,
    pub created_at: String,
}

/// Stores a question and its answer as the next two messages of a chat, together: either both are
/// kept or neither is. A chat that does not exist is an error.
pub fn save_exchange(
    store: &Store,
    chat_id: i64,
    question: &str,
    answer: &Answer,
) -> Result<(), String> {
    let (question, text) = (question.trim(), answer.answer.trim());
    if question.is_empty() || text.is_empty() {
        return Err("An empty message is not kept.".to_owned());
    }
    let sources = serde_json::to_string(&answer.sources).map_err(|error| error.to_string())?;
    store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            let revision_id: i64 = transaction.query_row(
                "SELECT revision_id FROM chats WHERE id = ?1",
                [chat_id],
                |row| row.get(0),
            )?;
            let insert = "INSERT INTO chat_messages (revision_id, chat_id, role, content, sources)
                          VALUES (?1, ?2, ?3, ?4, ?5)";
            transaction.execute(
                insert,
                rusqlite::params![
                    revision_id,
                    chat_id,
                    ChatRole::User.as_str(),
                    question,
                    "[]"
                ],
            )?;
            transaction.execute(
                insert,
                rusqlite::params![
                    revision_id,
                    chat_id,
                    ChatRole::Assistant.as_str(),
                    text,
                    sources
                ],
            )?;
            transaction.commit()
        })
        .map_err(|error| error.to_string())
}

/// The messages of a chat, oldest first. A chat with no messages, or that does not exist, gives
/// an empty list.
pub fn chat_history(store: &Store, chat_id: i64) -> Result<Vec<ChatMessage>, String> {
    store
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT id, chat_id, reply_to_id, role, content, sources, created_at
                   FROM chat_messages WHERE chat_id = ?1 ORDER BY id",
            )?;
            let rows = statement.query_map([chat_id], |row| {
                let role: String = row.get(3)?;
                let sources: String = row.get(5)?;
                Ok(ChatMessage {
                    id: row.get(0)?,
                    chat_id: row.get(1)?,
                    reply_to_id: row.get(2)?,
                    role: if role == "user" {
                        ChatRole::User
                    } else {
                        ChatRole::Assistant
                    },
                    content: row.get(4)?,
                    // A list that cannot be read is shown as no sources, not as a failure.
                    sources: serde_json::from_str(&sources).unwrap_or_default(),
                    created_at: row.get(6)?,
                })
            })?;
            rows.collect()
        })
        .map_err(|error| error.to_string())
}

/// Removes every message of a chat, and returns how many there were. Other chats are not touched.
pub fn clear_chat(store: &Store, chat_id: i64) -> Result<usize, String> {
    store
        .with_connection(|connection| {
            connection.execute("DELETE FROM chat_messages WHERE chat_id = ?1", [chat_id])
        })
        .map_err(|error| error.to_string())
}

/// [`clear_chat`], refused while a question about the revision is being answered: its answer
/// would be stored after the clearing and the chat would come back with it.
pub fn clear_chat_unless_asking(
    store: &Store,
    lock: &AskLock,
    revision_id: i64,
) -> Result<usize, String> {
    let Some(_guard) = lock.acquire(revision_id) else {
        return Err(
            "A question about this revision is being answered. Clear the chat when it has finished."
                .to_owned(),
        );
    };
    clear_chat(store, first_chat(store, revision_id)?)
}
