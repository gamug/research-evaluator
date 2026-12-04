//! The chats of a revision (FR-034): the rows of the `chats` table. The messages of a chat are
//! in `config::rag`, next to the code that asks the questions.

use super::store::Store;

/// The name a revision's first chat is given.
const FIRST_CHAT_NAME: &str = "Chat 1";

/// The id of the first chat of a revision, made if the revision has none, in one step, so two
/// reads never make two. A revision that does not exist is an error.
pub fn first_chat(store: &Store, revision_id: i64) -> Result<i64, String> {
    store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            let existing: Option<i64> = transaction.query_row(
                "SELECT MIN(id) FROM chats WHERE revision_id = ?1",
                [revision_id],
                |row| row.get(0),
            )?;
            let id = match existing {
                Some(id) => id,
                None => {
                    transaction.execute(
                        "INSERT INTO chats (revision_id, name) VALUES (?1, ?2)",
                        rusqlite::params![revision_id, FIRST_CHAT_NAME],
                    )?;
                    transaction.last_insert_rowid()
                }
            };
            transaction.commit()?;
            Ok(id)
        })
        .map_err(|error| error.to_string())
}
