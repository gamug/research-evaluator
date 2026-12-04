//! The text of a revision as chunks, and the state of its index (FR-028, adr-017). The chunker
//! (`parser::chunk`) decides where chunks start and end; this module only stores and reads them.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use super::store::Store;

/// Separates the chunks of a section when its text is put back together.
const CHUNK_SEPARATOR: &str = "\n\n";

/// A chunk to store. The position is assigned by [`write_chunks`] from the order given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewChunk<'a> {
    pub section: &'a str,
    pub text: &'a str,
}

/// A stored chunk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoredChunk {
    pub id: i64,
    pub ordinal: i64,
    pub section: String,
    pub text: String,
}

/// Where the indexing of a revision stands. `None` means no row: the revision was saved before
/// the text was kept, or indexing has not been queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexState {
    None,
    Pending,
    Indexing,
    Ready,
    Failed,
}

impl IndexState {
    fn as_str(self) -> Option<&'static str> {
        match self {
            IndexState::None => None,
            IndexState::Pending => Some("pending"),
            IndexState::Indexing => Some("indexing"),
            IndexState::Ready => Some("ready"),
            IndexState::Failed => Some("failed"),
        }
    }

    fn parse(text: &str) -> Self {
        match text {
            "pending" => IndexState::Pending,
            "indexing" => IndexState::Indexing,
            "ready" => IndexState::Ready,
            _ => IndexState::Failed,
        }
    }
}

/// The index row of a revision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexRecord {
    pub state: IndexState,
    pub model: Option<String>,
    pub error: Option<String>,
}

/// Replaces the chunks of a revision with `chunks`, in one transaction: either all of them are
/// stored, in the order given, or the earlier chunks stay as they were. The vectors of the
/// replaced chunks go too, because their chunk ids disappear.
pub fn write_chunks(
    store: &Store,
    revision_id: i64,
    chunks: &[NewChunk<'_>],
) -> Result<(), String> {
    store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            replace_chunks(&transaction, revision_id, chunks)?;
            transaction.commit()
        })
        .map_err(|error| error.to_string())
}

/// Replaces the chunks and their vectors of a revision on a connection that is already inside a
/// transaction, and returns the ids of the new chunks in order. The old vectors go first, since
/// the vector table has no foreign key. A revision that does not exist fails on the chunk
/// insert, so nothing is left.
pub(super) fn replace_chunks(
    connection: &rusqlite::Connection,
    revision_id: i64,
    chunks: &[NewChunk<'_>],
) -> Result<Vec<i64>, rusqlite::Error> {
    connection.execute(
        "DELETE FROM chunk_vectors WHERE chunk_id IN
           (SELECT id FROM revision_chunks WHERE revision_id = ?1)",
        [revision_id],
    )?;
    connection.execute(
        "DELETE FROM revision_chunks WHERE revision_id = ?1",
        [revision_id],
    )?;
    let mut ids = Vec::with_capacity(chunks.len());
    for (ordinal, chunk) in chunks.iter().enumerate() {
        connection.execute(
            "INSERT INTO revision_chunks (revision_id, ordinal, section, text)
             VALUES (?1, ?2, ?3, ?4)",
            params![revision_id, ordinal as i64, chunk.section, chunk.text],
        )?;
        ids.push(connection.last_insert_rowid());
    }
    Ok(ids)
}

/// The chunks of a revision in reading order. Empty when none are stored.
pub fn read_chunks(store: &Store, revision_id: i64) -> Result<Vec<StoredChunk>, String> {
    store
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT id, ordinal, section, text FROM revision_chunks
                 WHERE revision_id = ?1 ORDER BY ordinal",
            )?;
            let rows = statement.query_map([revision_id], |row| {
                Ok(StoredChunk {
                    id: row.get(0)?,
                    ordinal: row.get(1)?,
                    section: row.get(2)?,
                    text: row.get(3)?,
                })
            })?;
            rows.collect()
        })
        .map_err(|error| error.to_string())
}

/// The chunks of a revision with the given ids, in reading order. An id that is not a chunk of
/// this revision is ignored, so a chunk of another revision can never be returned.
pub fn read_chunks_by_id(
    store: &Store,
    revision_id: i64,
    ids: &[i64],
) -> Result<Vec<StoredChunk>, String> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let marks = vec!["?"; ids.len()].join(", ");
    store
        .with_connection(|connection| {
            let mut statement = connection.prepare(&format!(
                "SELECT id, ordinal, section, text FROM revision_chunks
                 WHERE revision_id = ?1 AND id IN ({marks}) ORDER BY ordinal"
            ))?;
            let mut values: Vec<i64> = vec![revision_id];
            values.extend_from_slice(ids);
            let rows = statement.query_map(rusqlite::params_from_iter(values), |row| {
                Ok(StoredChunk {
                    id: row.get(0)?,
                    ordinal: row.get(1)?,
                    section: row.get(2)?,
                    text: row.get(3)?,
                })
            })?;
            rows.collect()
        })
        .map_err(|error| error.to_string())
}

/// The text of every section of a revision, each as its chunks joined in order, by section label.
/// A revision with no text gives an empty map.
pub fn section_texts(
    store: &Store,
    revision_id: i64,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    let mut parts: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    for chunk in read_chunks(store, revision_id)? {
        parts.entry(chunk.section).or_default().push(chunk.text);
    }
    Ok(parts
        .into_iter()
        .map(|(section, texts)| (section, texts.join(CHUNK_SEPARATOR)))
        .collect())
}

/// The text of one section: its chunks joined in order, or `None` when it has no chunk.
pub fn section_text(
    store: &Store,
    revision_id: i64,
    section: &str,
) -> Result<Option<String>, String> {
    Ok(section_texts(store, revision_id)?.remove(section))
}

/// Records the state of the index of a revision. `IndexState::None` removes the row.
pub fn set_index_state(
    store: &Store,
    revision_id: i64,
    state: IndexState,
    model: Option<&str>,
    error: Option<&str>,
) -> Result<(), String> {
    store
        .with_connection(|connection| write_state(connection, revision_id, state, model, error))
        .map_err(|error| error.to_string())
}

/// [`set_index_state`] on a connection, so it can be part of a larger transaction.
pub(super) fn write_state(
    connection: &rusqlite::Connection,
    revision_id: i64,
    state: IndexState,
    model: Option<&str>,
    error: Option<&str>,
) -> Result<(), rusqlite::Error> {
    match state.as_str() {
        None => connection
            .execute(
                "DELETE FROM revision_index WHERE revision_id = ?1",
                [revision_id],
            )
            .map(|_| ()),
        Some(text) => connection
            .execute(
                "INSERT INTO revision_index (revision_id, state, model, error)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (revision_id) DO UPDATE SET
                   state = excluded.state, model = excluded.model, error = excluded.error,
                   updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
                params![revision_id, text, model, error],
            )
            .map(|_| ()),
    }
}

/// Marks every index that was `pending` or `indexing` as `failed` with `message`, and returns how
/// many. Called when the application starts: a job that was running when it closed cannot
/// continue, because the text it held in memory is gone.
pub fn fail_unfinished(store: &Store, message: &str) -> Result<usize, String> {
    store
        .with_connection(|connection| {
            connection.execute(
                "UPDATE revision_index
                 SET state = 'failed', error = ?1,
                     updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
                 WHERE state IN ('pending', 'indexing')",
                [message],
            )
        })
        .map_err(|error| error.to_string())
}

/// The state of the index of a revision; `IndexState::None` when it has no row.
pub fn index_state(store: &Store, revision_id: i64) -> Result<IndexRecord, String> {
    let row = store
        .with_connection(|connection| {
            connection
                .query_row(
                    "SELECT state, model, error FROM revision_index WHERE revision_id = ?1",
                    [revision_id],
                    |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, Option<String>>(1)?,
                            row.get::<_, Option<String>>(2)?,
                        ))
                    },
                )
                .optional()
        })
        .map_err(|error| error.to_string())?;
    Ok(match row {
        Some((state, model, error)) => IndexRecord {
            state: IndexState::parse(&state),
            model,
            error,
        },
        None => IndexRecord {
            state: IndexState::None,
            model: None,
            error: None,
        },
    })
}

/// The index state of every revision of a project, oldest first; `None` lists the revisions that
/// belong to no project. A revision with no index row reads as [`IndexState::None`].
pub fn project_index_states(
    store: &Store,
    project_id: Option<i64>,
) -> Result<Vec<(i64, IndexRecord)>, String> {
    let rows = store
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT r.id, i.state, i.model, i.error
                   FROM revisions r
                   LEFT JOIN revision_index i ON i.revision_id = r.id
                  WHERE r.project_id IS ?1
                  ORDER BY r.created_at, r.id",
            )?;
            let rows = statement.query_map([project_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .map_err(|error| error.to_string())?;
    Ok(rows
        .into_iter()
        .map(|(id, state, model, error)| {
            let state = state.map_or(IndexState::None, |text| IndexState::parse(&text));
            (
                id,
                IndexRecord {
                    state,
                    model,
                    error,
                },
            )
        })
        .collect())
}
