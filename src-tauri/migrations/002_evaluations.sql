-- Saved evaluations, written only when the user turns on persistence (FR-015, setting
-- `persist_evaluations`, off by default). The payload holds scores, justifications,
-- recommendations and metrics; the verbatim quotes taken from the document are not stored, and
-- neither is the document text or the folder of the file.
CREATE TABLE IF NOT EXISTS evaluations (
    id         INTEGER PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    file_name  TEXT,
    language   TEXT NOT NULL,
    overall    REAL,
    payload    TEXT NOT NULL
);
