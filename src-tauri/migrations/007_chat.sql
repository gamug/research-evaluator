-- The chat of each revision (FR-030, adr-017): the questions asked about it and the answers it
-- got, in the order they happened, so reopening the revision shows them. `sources` is a JSON list
-- of the section labels an answer used ('[]' for a question and for an answer that used none).
-- Messages are deleted with their revision. A cloned project starts with no chat.
CREATE TABLE chat_messages (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    revision_id INTEGER NOT NULL REFERENCES revisions (id) ON DELETE CASCADE,
    role        TEXT NOT NULL CHECK (role IN ('user', 'assistant')),
    content     TEXT NOT NULL,
    sources     TEXT NOT NULL DEFAULT '[]',
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- Reading a revision's chat in order, and the cascade from the revision.
CREATE INDEX chat_messages_revision ON chat_messages (revision_id, id);
