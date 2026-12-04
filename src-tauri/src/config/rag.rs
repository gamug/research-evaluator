//! Finding the excerpts of one revision that bear on a question (FR-029, adr-017). The question
//! is embedded on this computer and compared with the vectors of that revision's chunks; nothing
//! here calls the language model, so nothing leaves the machine.

use serde::Serialize;

use super::revision_text::{index_state, read_chunks_by_id, IndexState};
use super::store::Store;
use super::vectors::nearest;
use crate::embed::Embedder;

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
    let floor = embedder.min_similarity();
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
