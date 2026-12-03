-- Non-secret application settings. The API key is never stored here: it lives only in the
-- Windows Credential Manager (adr-009).
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);
