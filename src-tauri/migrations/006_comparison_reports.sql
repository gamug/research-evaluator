-- The change report of each changed section of a comparison, written by the model after the owner
-- confirmed the cost (FR-027, adr-020), so reopening a comparison costs nothing. `revision_a` is
-- the older revision and `revision_b` the newer one, whatever order the user chose them in.
-- `report` is JSON with the prompt version, the language and the validated report. Reports are
-- deleted with either revision, and when a retried step replaces the evaluation one of them was
-- built on (`Store::update_revision_result`). A cloned project starts with no reports.
CREATE TABLE comparison_reports (
    revision_a INTEGER NOT NULL REFERENCES revisions (id) ON DELETE CASCADE,
    revision_b INTEGER NOT NULL REFERENCES revisions (id) ON DELETE CASCADE,
    section    TEXT NOT NULL,
    report     TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    PRIMARY KEY (revision_a, revision_b, section)
);

-- The primary key serves revision_a; this serves the cascade from revision_b.
CREATE INDEX comparison_reports_b ON comparison_reports (revision_b);
