//! Projects: named groups of revisions of one document (FR-019, adr-016). Projects always live
//! in SQLite, independent of the `persist_evaluations` setting.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use super::store::Store;

/// The longest project name, in characters.
pub const MAX_NAME_CHARS: usize = 120;

/// A project as the project manager lists it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectSummary {
    pub id: i64,
    pub name: String,
    pub created_at: String,
    pub revision_count: i64,
    /// The date of the newest revision, `None` for a project without revisions.
    pub last_revision_at: Option<String>,
    /// The overall score of the newest revision, `None` when there is none or it has no score.
    pub latest_overall: Option<f64>,
}

/// Trims a project name and checks it. The error is a sentence for the user.
pub fn normalize_project_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a project name.".to_owned());
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(format!(
            "A project name can have at most {MAX_NAME_CHARS} characters."
        ));
    }
    // The window shows a fixed "Unfiled" group; a project with that name would look like it.
    if name.eq_ignore_ascii_case("unfiled") {
        return Err(
            "The name \"Unfiled\" is kept for revisions that are in no project.".to_owned(),
        );
    }
    Ok(name.to_owned())
}

fn name_taken(name: &str) -> String {
    format!("A project named \"{name}\" already exists.")
}

/// Whether another project (not `except`) already has this name. The store lock is held by the
/// caller, so the check and the write that follows cannot be separated by another writer.
fn name_in_use(
    connection: &rusqlite::Connection,
    name: &str,
    except: Option<i64>,
) -> Result<bool, rusqlite::Error> {
    let found: Option<i64> = connection
        .query_row(
            "SELECT id FROM projects WHERE name = ?1 AND id IS NOT ?2",
            params![name, except],
            |row| row.get(0),
        )
        .optional()?;
    Ok(found.is_some())
}

/// Creates a project and returns its id.
pub fn create_project(store: &Store, name: &str) -> Result<i64, String> {
    let name = normalize_project_name(name)?;
    store
        .with_connection(|connection| {
            if name_in_use(connection, &name, None)? {
                return Ok(Err(name_taken(&name)));
            }
            connection.execute("INSERT INTO projects (name) VALUES (?1)", [&name])?;
            Ok(Ok(connection.last_insert_rowid()))
        })
        .map_err(|error| error.to_string())?
}

/// The projects, newest first.
pub fn list_projects(store: &Store) -> Result<Vec<ProjectSummary>, String> {
    store
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT p.id, p.name, p.created_at,
                        (SELECT COUNT(*) FROM revisions r WHERE r.project_id = p.id),
                        (SELECT r.created_at FROM revisions r WHERE r.project_id = p.id
                           ORDER BY r.created_at DESC, r.id DESC LIMIT 1),
                        (SELECT r.overall FROM revisions r WHERE r.project_id = p.id
                           ORDER BY r.created_at DESC, r.id DESC LIMIT 1)
                 FROM projects p ORDER BY p.created_at DESC, p.id DESC",
            )?;
            let rows = statement
                .query_map([], |row| {
                    Ok(ProjectSummary {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        created_at: row.get(2)?,
                        revision_count: row.get(3)?,
                        last_revision_at: row.get(4)?,
                        latest_overall: row.get(5)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .map_err(|error| error.to_string())
}

/// Renames a project. Its revisions stay with it.
pub fn rename_project(store: &Store, id: i64, name: &str) -> Result<(), String> {
    let name = normalize_project_name(name)?;
    store
        .with_connection(|connection| {
            if name_in_use(connection, &name, Some(id))? {
                return Ok(Err(name_taken(&name)));
            }
            let changed = connection.execute(
                "UPDATE projects SET name = ?1 WHERE id = ?2",
                params![name, id],
            )?;
            Ok(if changed == 0 {
                Err("The project does not exist.".to_owned())
            } else {
                Ok(())
            })
        })
        .map_err(|error| error.to_string())?
}

/// Deletes a project and, through the foreign key, all its revisions.
pub fn delete_project(store: &Store, id: i64) -> Result<(), String> {
    let changed = store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            // The vector table has no foreign key, so its rows go first, in the same transaction.
            transaction.execute(
                "DELETE FROM chunk_vectors WHERE chunk_id IN
                   (SELECT c.id FROM revision_chunks c
                      JOIN revisions r ON r.id = c.revision_id WHERE r.project_id = ?1)",
                [id],
            )?;
            let changed = transaction.execute("DELETE FROM projects WHERE id = ?1", [id])?;
            transaction.commit()?;
            Ok(changed)
        })
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("The project does not exist.".to_owned());
    }
    Ok(())
}

/// The id of the project with this name, if any.
pub fn find_project(store: &Store, name: &str) -> Result<Option<i64>, String> {
    store
        .with_connection(|connection| {
            connection
                .query_row("SELECT id FROM projects WHERE name = ?1", [name], |row| {
                    row.get(0)
                })
                .optional()
        })
        .map_err(|error| error.to_string())
}

/// A revision of a project that already has the same content as a submitted file (FR-021).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Duplicate {
    pub revision_id: i64,
    pub created_at: String,
    pub label: Option<String>,
}

impl Duplicate {
    /// The sentence shown to the user, naming the revision.
    pub fn message(&self) -> String {
        let name = match self.label.as_deref().map(str::trim) {
            Some(label) if !label.is_empty() => label.to_owned(),
            _ => format!("#{}", self.revision_id),
        };
        let date = self.created_at.get(..10).unwrap_or(&self.created_at);
        format!("This content is already in revision {name} ({date}).")
    }
}

/// The newest revision of `project_id` whose whole-text hash is `content_hash`, if any. `None`
/// looks among the revisions that belong to no project. Other projects are not looked at: the
/// same content may be a revision of two projects.
pub fn find_duplicate(
    store: &Store,
    project_id: Option<i64>,
    content_hash: &str,
) -> Result<Option<Duplicate>, String> {
    store
        .with_connection(|connection| {
            connection
                .query_row(
                    "SELECT id, created_at, label FROM revisions
                     WHERE project_id IS ?1 AND content_hash = ?2
                     ORDER BY created_at DESC, id DESC LIMIT 1",
                    params![project_id, content_hash],
                    |row| {
                        Ok(Duplicate {
                            revision_id: row.get(0)?,
                            created_at: row.get(1)?,
                            label: row.get(2)?,
                        })
                    },
                )
                .optional()
        })
        .map_err(|error| error.to_string())
}

/// One point of a project's timeline: no stored report, only what a point shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TimelinePoint {
    pub revision_id: i64,
    pub created_at: String,
    pub label: Option<String>,
    pub file_name: Option<String>,
    pub overall: Option<f64>,
}

/// The revisions of a project, oldest first; `None` lists the revisions that belong to no project
/// (Unfiled). The payload is not read.
pub fn project_timeline(
    store: &Store,
    project_id: Option<i64>,
) -> Result<Vec<TimelinePoint>, String> {
    store
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT id, created_at, label, file_name, overall FROM revisions
                 WHERE project_id IS ?1 ORDER BY created_at ASC, id ASC",
            )?;
            let rows = statement
                .query_map([project_id], |row| {
                    Ok(TimelinePoint {
                        revision_id: row.get(0)?,
                        created_at: row.get(1)?,
                        label: row.get(2)?,
                        file_name: row.get(3)?,
                        overall: row.get(4)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .map_err(|error| error.to_string())
}

/// One revision as the sidebar lists it: no stored report, only what a row shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RevisionRow {
    pub revision_id: i64,
    /// `None` for a revision that belongs to no project (Unfiled).
    pub project_id: Option<i64>,
    pub created_at: String,
    pub label: Option<String>,
    pub file_name: Option<String>,
    pub overall: Option<f64>,
}

/// Every revision, newest first, whatever project it belongs to. The payload is not read.
pub fn list_revisions(store: &Store) -> Result<Vec<RevisionRow>, String> {
    store
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT id, project_id, created_at, label, file_name, overall FROM revisions
                 ORDER BY created_at DESC, id DESC",
            )?;
            let rows = statement
                .query_map([], |row| {
                    Ok(RevisionRow {
                        revision_id: row.get(0)?,
                        project_id: row.get(1)?,
                        created_at: row.get(2)?,
                        label: row.get(3)?,
                        file_name: row.get(4)?,
                        overall: row.get(5)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .map_err(|error| error.to_string())
}

/// The stored report of a revision, as the JSON the evaluation produced (without the verbatim
/// quotes, which are never stored).
pub fn get_revision(store: &Store, revision_id: i64) -> Result<serde_json::Value, String> {
    let payload: Option<String> = store
        .with_connection(|connection| {
            connection
                .query_row(
                    "SELECT payload FROM revisions WHERE id = ?1",
                    [revision_id],
                    |row| row.get(0),
                )
                .optional()
        })
        .map_err(|error| error.to_string())?;
    let payload = payload.ok_or_else(|| "The revision does not exist.".to_owned())?;
    serde_json::from_str(&payload).map_err(|_| "The stored revision could not be read.".to_owned())
}

/// Deletes one revision. The other revisions of the project stay, and the content of the deleted
/// one can be evaluated again, because the duplicate check reads only stored revisions.
pub fn delete_revision(store: &Store, revision_id: i64) -> Result<(), String> {
    let changed = store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            // The vector table has no foreign key, so its rows go first, in the same transaction.
            transaction.execute(
                "DELETE FROM chunk_vectors WHERE chunk_id IN
                   (SELECT id FROM revision_chunks WHERE revision_id = ?1)",
                [revision_id],
            )?;
            let changed =
                transaction.execute("DELETE FROM revisions WHERE id = ?1", [revision_id])?;
            transaction.commit()?;
            Ok(changed)
        })
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("The revision does not exist.".to_owned());
    }
    Ok(())
}

/// Moves a revision to `project_id`, or to Unfiled when it is `None`. It is refused, with nothing
/// changed, when the project does not exist or already holds a revision with the same content
/// (the duplicate rule of FR-021). The stored change reports of the revision are deleted in the
/// same transaction: a report belongs to a pair of revisions of one project, and the pair no
/// longer exists. Its chat, text and index stay with it.
pub fn move_revision(
    store: &Store,
    revision_id: i64,
    project_id: Option<i64>,
) -> Result<(), String> {
    store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            let current: Option<(Option<i64>, String)> = transaction
                .query_row(
                    "SELECT project_id, content_hash FROM revisions WHERE id = ?1",
                    [revision_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            let Some((from, content_hash)) = current else {
                return Ok(Err("The revision does not exist.".to_owned()));
            };
            if let Some(target) = project_id {
                let exists: Option<i64> = transaction
                    .query_row("SELECT id FROM projects WHERE id = ?1", [target], |row| {
                        row.get(0)
                    })
                    .optional()?;
                if exists.is_none() {
                    return Ok(Err("The project does not exist.".to_owned()));
                }
            }
            if from == project_id {
                return Ok(Ok(()));
            }
            let duplicate = transaction
                .query_row(
                    "SELECT id, created_at, label FROM revisions
                     WHERE project_id IS ?1 AND content_hash = ?2 AND id != ?3
                     ORDER BY created_at DESC, id DESC LIMIT 1",
                    params![project_id, content_hash, revision_id],
                    |row| {
                        Ok(Duplicate {
                            revision_id: row.get(0)?,
                            created_at: row.get(1)?,
                            label: row.get(2)?,
                        })
                    },
                )
                .optional()?;
            if let Some(duplicate) = duplicate {
                return Ok(Err(duplicate.message()));
            }
            transaction.execute(
                "UPDATE revisions SET project_id = ?1 WHERE id = ?2",
                params![project_id, revision_id],
            )?;
            transaction.execute(
                "DELETE FROM comparison_reports WHERE revision_a = ?1 OR revision_b = ?1",
                [revision_id],
            )?;
            transaction.commit()?;
            Ok(Ok(()))
        })
        .map_err(|error| error.to_string())?
}

/// Gives a revision a name. The name is trimmed; a blank name removes it, so the revision is
/// shown by its number again.
pub fn rename_revision(store: &Store, revision_id: i64, label: &str) -> Result<(), String> {
    let label = label.trim();
    if label.chars().count() > MAX_NAME_CHARS {
        return Err(format!(
            "A revision name can have at most {MAX_NAME_CHARS} characters."
        ));
    }
    let label = (!label.is_empty()).then_some(label);
    let changed = store
        .with_connection(|connection| {
            connection.execute(
                "UPDATE revisions SET label = ?1 WHERE id = ?2",
                params![label, revision_id],
            )
        })
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("The revision does not exist.".to_owned());
    }
    Ok(())
}

/// Copies a project and all its revisions into a new project called `new_name`, in one
/// transaction: either the whole copy exists or nothing does. Dates, labels, scores and
/// fingerprints are kept, so the clone refuses the same content as the source (FR-021), and
/// `cloned_from` records the source. Returns the id of the new project.
pub fn clone_project(store: &Store, source_id: i64, new_name: &str) -> Result<i64, String> {
    let name = normalize_project_name(new_name)?;
    store
        .with_connection(|connection| {
            let transaction = connection.transaction()?;
            let exists: Option<i64> = transaction
                .query_row(
                    "SELECT id FROM projects WHERE id = ?1",
                    [source_id],
                    |row| row.get(0),
                )
                .optional()?;
            if exists.is_none() {
                return Ok(Err("The project does not exist.".to_owned()));
            }
            if name_in_use(&transaction, &name, None)? {
                return Ok(Err(name_taken(&name)));
            }
            transaction.execute(
                "INSERT INTO projects (name, cloned_from) VALUES (?1, ?2)",
                params![name, source_id],
            )?;
            let new_id = transaction.last_insert_rowid();
            let originals: Vec<i64> = transaction
                .prepare("SELECT id FROM revisions WHERE project_id = ?1 ORDER BY id")?
                .query_map([source_id], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            for original in originals {
                transaction.execute(
                    "INSERT INTO revisions
                       (project_id, created_at, label, file_name, content_hash, section_hashes,
                        overall, payload)
                     SELECT ?1, created_at, label, file_name, content_hash, section_hashes,
                            overall, payload
                     FROM revisions WHERE id = ?2",
                    params![new_id, original],
                )?;
                let copy = transaction.last_insert_rowid();
                copy_text(&transaction, original, copy)?;
            }
            transaction.commit()?;
            Ok(Ok(new_id))
        })
        .map_err(|error| error.to_string())?
}

/// Copies the chunks, the vectors and the index state of one revision to its clone, inside the
/// clone's transaction. The copy has its own chunk ids. An index that is not finished
/// (`pending` or `indexing`) is not copied: its text is not stored yet and its job belongs to
/// the source revision.
fn copy_text(
    transaction: &rusqlite::Transaction<'_>,
    original: i64,
    copy: i64,
) -> Result<(), rusqlite::Error> {
    transaction.execute(
        "INSERT INTO revision_chunks (revision_id, ordinal, section, text)
         SELECT ?1, ordinal, section, text FROM revision_chunks
         WHERE revision_id = ?2 ORDER BY ordinal",
        params![copy, original],
    )?;
    let pairs: Vec<(i64, i64)> = transaction
        .prepare(
            "SELECT o.id, n.id FROM revision_chunks o
               JOIN revision_chunks n ON n.ordinal = o.ordinal
             WHERE o.revision_id = ?1 AND n.revision_id = ?2",
        )?
        .query_map(params![original, copy], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<_, _>>()?;
    // One insert per vector, on purpose: each copy needs its own new chunk id, and a revision has
    // about a hundred chunks. A bulk insert would have to keep that old-to-new mapping straight.
    for (old_chunk, new_chunk) in pairs {
        transaction.execute(
            "INSERT INTO chunk_vectors (chunk_id, revision_id, embedding)
             SELECT ?1, ?2, embedding FROM chunk_vectors WHERE chunk_id = ?3",
            params![new_chunk, copy, old_chunk],
        )?;
    }
    transaction.execute(
        "INSERT INTO revision_index (revision_id, state, model, error, updated_at)
         SELECT ?1, state, model, error, updated_at FROM revision_index
         WHERE revision_id = ?2 AND state IN ('ready', 'failed')",
        params![copy, original],
    )?;
    Ok(())
}
