-- Projects and their revisions (FR-019, FR-020, adr-016). A project always saves its evaluations,
-- independent of the `persist_evaluations` setting. A revision keeps the report payload without
-- the verbatim quotes, a SHA-256 of the normalized extracted text (`content_hash`) and one SHA-256
-- per section (`section_hashes`, JSON). No document text and no file folder is stored (adr-014).
CREATE TABLE projects (
    id          INTEGER PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL UNIQUE,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    cloned_from INTEGER
);

CREATE TABLE revisions (
    id             INTEGER PRIMARY KEY NOT NULL,
    project_id     INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    label          TEXT,
    file_name      TEXT,
    content_hash   TEXT NOT NULL,
    section_hashes TEXT NOT NULL,
    overall        REAL,
    payload        TEXT NOT NULL
);

CREATE INDEX revisions_project_content ON revisions (project_id, content_hash);
