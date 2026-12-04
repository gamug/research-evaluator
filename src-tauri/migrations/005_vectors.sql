-- One vector per chunk of a revision, searched by cosine distance (FR-028, adr-018). `vec0` is a
-- virtual table of the sqlite-vec extension, loaded when the store opens. `revision_id` is a
-- partition key, so a search can be limited to one revision. The size 384 is that of the
-- embedding model (adr-019); another model means a new migration and a re-index.
-- A virtual table has no foreign keys, so deleting a revision, a project or a clone removes and
-- copies its vectors in code (`config::projects`), in the same transaction.
CREATE VIRTUAL TABLE chunk_vectors USING vec0(
    chunk_id    INTEGER PRIMARY KEY,
    revision_id INTEGER PARTITION KEY,
    embedding   FLOAT[384] DISTANCE_METRIC=cosine
);
