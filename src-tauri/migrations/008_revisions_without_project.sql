-- A revision may belong to no project (FR-032, adr-021): `project_id` becomes nullable, and NULL
-- means "Unfiled". SQLite cannot drop a NOT NULL in place, so the table is rebuilt. The migration
-- runner turns foreign keys off for it, so dropping the old table does not delete the chunks, the
-- index rows, the reports and the chat that point at `revisions`, and checks them before it
-- commits. Ids and every other column are copied as they are.
CREATE TABLE revisions_new (
    id             INTEGER PRIMARY KEY NOT NULL,
    project_id     INTEGER REFERENCES projects (id) ON DELETE CASCADE,
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    label          TEXT,
    file_name      TEXT,
    content_hash   TEXT NOT NULL,
    section_hashes TEXT NOT NULL,
    overall        REAL,
    payload        TEXT NOT NULL
);

INSERT INTO revisions_new
    (id, project_id, created_at, label, file_name, content_hash, section_hashes, overall, payload)
SELECT id, project_id, created_at, label, file_name, content_hash, section_hashes, overall, payload
FROM revisions;

DROP TABLE revisions;
ALTER TABLE revisions_new RENAME TO revisions;

CREATE INDEX revisions_project_content ON revisions (project_id, content_hash);
