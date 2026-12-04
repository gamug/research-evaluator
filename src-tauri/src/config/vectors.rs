//! Vectors of the chunks of a revision, in the `chunk_vectors` table of the sqlite-vec extension
//! (FR-028, adr-018). The extension is loaded for every connection by [`register_extension`].

use std::sync::Once;

use rusqlite::params;

use super::store::Store;

/// The size of every stored vector: that of the embedding model (`embed::onnx::MODEL_DIMENSION`,
/// checked by a test), and the size written in migration 005.
pub const VECTOR_DIMENSION: usize = 384;

/// A chunk found by [`nearest`] and its cosine distance to the question (0 is identical).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Neighbour {
    pub chunk_id: i64,
    pub distance: f32,
}

/// Makes SQLite load sqlite-vec into every connection opened afterwards. Safe to call many
/// times; it acts once.
pub(super) fn register_extension() {
    static REGISTER: Once = Once::new();
    REGISTER.call_once(|| {
        // SAFETY: `sqlite3_vec_init` is the entry point the extension exports for exactly this
        // purpose; SQLite calls it with its own arguments. The cast only gives it the
        // signature `sqlite3_auto_extension` expects.
        unsafe {
            rusqlite::ffi::sqlite3_auto_extension(Some(std::mem::transmute::<
                *const (),
                unsafe extern "C" fn(
                    *mut rusqlite::ffi::sqlite3,
                    *mut *mut std::os::raw::c_char,
                    *const rusqlite::ffi::sqlite3_api_routines,
                ) -> std::os::raw::c_int,
            >(
                sqlite_vec::sqlite3_vec_init as *const (),
            )));
        }
    });
}

pub(super) fn check_size(vector: &[f32]) -> Result<(), String> {
    if vector.len() == VECTOR_DIMENSION {
        Ok(())
    } else {
        Err(format!(
            "A vector has {} numbers; the index needs {VECTOR_DIMENSION}.",
            vector.len()
        ))
    }
}

/// A vector as the bytes sqlite-vec reads: 32-bit floats, little-endian.
fn bytes(vector: &[f32]) -> Vec<u8> {
    vector.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// Stores the vector of each chunk of `revision_id` in one transaction. Every vector is checked
/// first, so a bad one stores nothing. A chunk that already has a vector is replaced.
pub fn put_vectors(
    store: &Store,
    revision_id: i64,
    vectors: &[(i64, Vec<f32>)],
) -> Result<(), String> {
    for (_, vector) in vectors {
        check_size(vector)?;
    }
    store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            insert_vectors(&transaction, revision_id, vectors)?;
            transaction.commit()
        })
        .map_err(|error| error.to_string())
}

/// [`put_vectors`] on a connection that is already inside a transaction. The caller has checked
/// the sizes.
pub(super) fn insert_vectors(
    connection: &rusqlite::Connection,
    revision_id: i64,
    vectors: &[(i64, Vec<f32>)],
) -> Result<(), rusqlite::Error> {
    for (chunk_id, vector) in vectors {
        connection.execute("DELETE FROM chunk_vectors WHERE chunk_id = ?1", [chunk_id])?;
        connection.execute(
            "INSERT INTO chunk_vectors (chunk_id, revision_id, embedding) VALUES (?1, ?2, ?3)",
            params![chunk_id, revision_id, bytes(vector)],
        )?;
    }
    Ok(())
}

/// The `k` chunks of `revision_id` closest to `query`, closest first. A revision with no
/// vectors, or that does not exist, gives an empty list.
pub fn nearest(
    store: &Store,
    revision_id: i64,
    query: &[f32],
    k: usize,
) -> Result<Vec<Neighbour>, String> {
    check_size(query)?;
    if k == 0 {
        return Ok(vec![]);
    }
    store
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT chunk_id, distance FROM chunk_vectors
                 WHERE embedding MATCH ?1 AND k = ?2 AND revision_id = ?3
                 ORDER BY distance",
            )?;
            let rows =
                statement.query_map(params![bytes(query), k as i64, revision_id], |row| {
                    Ok(Neighbour {
                        chunk_id: row.get(0)?,
                        distance: row.get::<_, f64>(1)? as f32,
                    })
                })?;
            rows.collect()
        })
        .map_err(|error| error.to_string())
}

/// The version of the loaded extension, such as `v0.1.9`. A diagnostic for tests.
#[doc(hidden)]
pub fn vec_version(store: &Store) -> Result<String, String> {
    store
        .with_connection(|connection| {
            connection.query_row("SELECT vec_version()", [], |r| r.get(0))
        })
        .map_err(|error| error.to_string())
}
