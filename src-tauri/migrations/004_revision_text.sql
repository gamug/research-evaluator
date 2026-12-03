-- The text of a revision, kept in pieces so the owner can chat with it and compare the text of
-- two revisions (FR-026, FR-028, adr-017). A chunk is paragraph-aligned, never crosses a section,
-- and does not overlap its neighbours, so a section's text is its chunks joined in order. Chunks
-- and the index row are deleted with their revision. Revisions saved before this migration have
-- no rows here and read as index state "none".
CREATE TABLE revision_chunks (
    id          INTEGER PRIMARY KEY NOT NULL,
    revision_id INTEGER NOT NULL REFERENCES revisions (id) ON DELETE CASCADE,
    ordinal     INTEGER NOT NULL,
    section     TEXT NOT NULL,
    text        TEXT NOT NULL,
    UNIQUE (revision_id, ordinal)
);

CREATE TABLE revision_index (
    revision_id INTEGER PRIMARY KEY NOT NULL REFERENCES revisions (id) ON DELETE CASCADE,
    state       TEXT NOT NULL CHECK (state IN ('pending', 'indexing', 'ready', 'failed')),
    model       TEXT,
    error       TEXT,
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
