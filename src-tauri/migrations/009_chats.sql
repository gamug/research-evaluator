-- Several chats per revision (FR-034). A chat has a name, and the summary of its old messages
-- with the id of the last message the summary covers. A message belongs to a chat and may reply
-- to an earlier message; its revision_id stays, so the cascade from the revision and the old
-- queries keep working. A chat of a deleted revision and the messages of a deleted chat are
-- deleted too; a message whose quoted message is deleted loses only the link.
CREATE TABLE chats (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    revision_id      INTEGER NOT NULL REFERENCES revisions (id) ON DELETE CASCADE,
    name             TEXT NOT NULL,
    -- 1 while the name is "Chat N" and the first question may still name the chat.
    auto_named       INTEGER NOT NULL DEFAULT 1 CHECK (auto_named IN (0, 1)),
    summary          TEXT NOT NULL DEFAULT '',
    summarised_up_to INTEGER NOT NULL DEFAULT 0,
    created_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
CREATE INDEX chats_revision ON chats (revision_id, id);

-- SQLite cannot add a NOT NULL column without a default, so chat_id is nullable in the schema;
-- every row is given a chat below and the application always sets it.
ALTER TABLE chat_messages ADD COLUMN chat_id INTEGER REFERENCES chats (id) ON DELETE CASCADE;
ALTER TABLE chat_messages ADD COLUMN reply_to_id INTEGER REFERENCES chat_messages (id)
    ON DELETE SET NULL;

-- The messages already kept move into one chat per revision, in the order they were written. A
-- message whose revision is already gone (a database that had a broken row before) gets no chat,
-- so the migration adds no broken reference of its own.
INSERT INTO chats (revision_id, name, auto_named)
    SELECT DISTINCT revision_id, 'Chat 1', 0 FROM chat_messages
     WHERE revision_id IN (SELECT id FROM revisions);
UPDATE chat_messages
   SET chat_id = (SELECT chats.id FROM chats WHERE chats.revision_id = chat_messages.revision_id);

CREATE INDEX chat_messages_chat ON chat_messages (chat_id, id);
