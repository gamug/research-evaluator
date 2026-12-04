//! Indexing the text of a revision: cut it into chunks, give each chunk a vector with the local
//! embedder and store both with the revision (FR-028, adr-017, adr-018). Nothing here sends text
//! anywhere: the embedder runs on this computer.

use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::OptionalExtension;

use crate::embed::Embedder;
use crate::parser::chunk::chunk;
use crate::parser::fingerprint::{fingerprint, Fingerprint};
use crate::parser::model::Document;
use crate::parser::parse_document;

use super::index_worker::IndexHandle;
use super::revision_text::{index_state, replace_chunks, write_state, IndexState, NewChunk};
use super::store::Store;
use super::vectors::{check_size, insert_vectors, VECTOR_DIMENSION};

/// Indexes `document` as the text of `revision_id`. The state goes `indexing`, then `ready`; on
/// any error the state is `failed` with the reason and the error is returned.
///
/// The embedding runs first, outside any transaction, and the chunks, the vectors and the
/// `ready` state are then written together, chunks first. So a failure leaves the text that was
/// stored before, and a revision deleted in the meantime makes the chunk insert fail on its
/// foreign key and leaves nothing, vectors included. Indexing again replaces the earlier chunks
/// and vectors.
///
/// Decisions callers rely on:
/// - The state turns `failed` on any error, even when nothing was changed and the text stored
///   earlier is still there. Chat is off until a retry succeeds; that is simpler and safer than
///   guessing whether the old text still matches the revision.
/// - Two calls for the same revision at the same time would race on the state row. The caller
///   serialises them: the background worker runs one job at a time.
/// - The embedder gets every chunk in one call and does its own batching (the ONNX one runs 16
///   at a time), so do not wrap it in another batching loop.
pub fn index_revision(
    store: &Store,
    embedder: &dyn Embedder,
    revision_id: i64,
    document: &Document,
) -> Result<(), String> {
    let model = embedder.model_id().to_owned();
    // Fails when the revision does not exist, and then there is nothing to mark as failed.
    store
        .with_connection(|connection| {
            write_state(
                connection,
                revision_id,
                IndexState::Indexing,
                Some(&model),
                None,
            )
        })
        .map_err(|error| error.to_string())?;
    let result = embed_and_store(store, embedder, revision_id, document, &model);
    if let Err(message) = &result {
        // Best effort: if the revision is gone this fails too, and there is no row to keep.
        let _ = store.with_connection(|connection| {
            write_state(
                connection,
                revision_id,
                IndexState::Failed,
                Some(&model),
                Some(message),
            )
        });
    }
    result
}

fn embed_and_store(
    store: &Store,
    embedder: &dyn Embedder,
    revision_id: i64,
    document: &Document,
    model: &str,
) -> Result<(), String> {
    if embedder.dimension() != VECTOR_DIMENSION {
        return Err(format!(
            "The embedding model gives vectors of {} numbers; the index needs {VECTOR_DIMENSION}.",
            embedder.dimension()
        ));
    }
    let chunks = chunk(document);
    let texts: Vec<String> = chunks.iter().map(|c| c.text.clone()).collect();
    let vectors = embedder.embed(&texts).map_err(|error| error.0)?;
    if vectors.len() != texts.len() {
        return Err("The embedding model returned the wrong number of vectors.".to_owned());
    }
    for vector in &vectors {
        check_size(vector)?;
    }
    let new_chunks: Vec<NewChunk<'_>> = chunks
        .iter()
        .map(|c| NewChunk {
            section: &c.section,
            text: &c.text,
        })
        .collect();
    store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            let ids = replace_chunks(&transaction, revision_id, &new_chunks)?;
            let items: Vec<(i64, Vec<f32>)> = ids.into_iter().zip(vectors).collect();
            insert_vectors(&transaction, revision_id, &items)?;
            write_state(
                &transaction,
                revision_id,
                IndexState::Ready,
                Some(model),
                None,
            )?;
            transaction.commit()
        })
        .map_err(|error| error.to_string())
}

/// What the user is told when the file is not the one the revision came from.
pub const WRONG_FILE: &str = "This file is not the one this revision was made from.";

/// Whether `print` is the fingerprint the revision was saved with: the whole text, and every
/// section the revision recorded. The whole-text hash does not cover where the headings are, and
/// the chunks are labelled by section, so the sections must agree too. A revision that recorded
/// no sections (or whose record cannot be read) is matched on the whole text alone.
fn matches_revision(print: &Fingerprint, whole: &str, sections_json: &str) -> bool {
    if print.whole != whole {
        return false;
    }
    let recorded: BTreeMap<String, String> =
        serde_json::from_str(sections_json).unwrap_or_default();
    recorded
        .iter()
        .all(|(key, hash)| print.sections.get(key) == Some(hash))
}

/// Adds the text of an older revision, one saved before the text was kept, from the file it was
/// made from (FR-031). The file is accepted only if its fingerprint equals the one stored with
/// the revision (the whole text and each section), so the text can never disagree with the evaluation. It is then
/// queued for indexing like any other revision.
///
/// A revision that is queued, being indexed or ready is refused: its text is already there. One
/// with no text, or whose indexing failed, is accepted.
pub fn add_text_from_file(
    store: &Store,
    indexer: &IndexHandle,
    revision_id: i64,
    path: &Path,
) -> Result<(), String> {
    let stored: Option<(String, String)> = store
        .with_connection(|connection| {
            connection
                .query_row(
                    "SELECT content_hash, section_hashes FROM revisions WHERE id = ?1",
                    [revision_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
        })
        .map_err(|error| error.to_string())?;
    let Some((stored_hash, stored_sections)) = stored else {
        return Err("The revision does not exist.".to_owned());
    };
    match index_state(store, revision_id)?.state {
        IndexState::None | IndexState::Failed => {}
        IndexState::Pending | IndexState::Indexing | IndexState::Ready => {
            return Err("This revision already has its text.".to_owned());
        }
    }
    let document = parse_document(path).map_err(|error| error.to_string())?;
    if !matches_revision(&fingerprint(&document), &stored_hash, &stored_sections) {
        return Err(WRONG_FILE.to_owned());
    }
    indexer.enqueue(revision_id, document)
}
