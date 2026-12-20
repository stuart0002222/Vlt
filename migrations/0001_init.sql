-- Vlt initial schema.
-- The files on the Vault drive are the record. This database is an index
-- that can be rebuilt from them (build step 8: Rescan).

CREATE TABLE issuers (
    id          INTEGER PRIMARY KEY,
    name        TEXT    NOT NULL UNIQUE COLLATE NOCASE,
    match_words TEXT    NOT NULL DEFAULT ''          -- comma-separated words that identify this issuer
);

CREATE TABLE tags (
    id     INTEGER PRIMARY KEY,
    name   TEXT NOT NULL UNIQUE COLLATE NOCASE,
    colour TEXT NOT NULL DEFAULT '#7dd3c0'
);

CREATE TABLE documents (
    id              INTEGER PRIMARY KEY,
    title           TEXT    NOT NULL,
    issuer_id       INTEGER REFERENCES issuers(id) ON DELETE SET NULL,
    doc_date        TEXT,                              -- ISO 8601 (YYYY-MM-DD); shown as DD/MM/YYYY
    doc_type        TEXT,
    path            TEXT    NOT NULL UNIQUE,           -- relative to VLT_DATA_DIR
    sha256          TEXT    NOT NULL,
    size            INTEGER NOT NULL,
    current_version INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
CREATE INDEX documents_sha256 ON documents(sha256);
CREATE INDEX documents_updated ON documents(updated_at);

CREATE TABLE document_versions (
    document_id INTEGER NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    version     INTEGER NOT NULL,
    path        TEXT    NOT NULL,
    sha256      TEXT    NOT NULL,
    size        INTEGER NOT NULL,
    note        TEXT    NOT NULL DEFAULT '',
    uploaded_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    PRIMARY KEY (document_id, version)
);

CREATE TABLE projects (
    id              INTEGER PRIMARY KEY,
    slug            TEXT    NOT NULL UNIQUE,
    name            TEXT    NOT NULL,
    description     TEXT    NOT NULL DEFAULT '',
    language        TEXT,
    current_version INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TABLE project_versions (
    project_id    INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    version       INTEGER NOT NULL,
    message       TEXT    NOT NULL DEFAULT '',
    manifest_path TEXT    NOT NULL,
    created_at    TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    PRIMARY KEY (project_id, version)
);

CREATE TABLE item_tags (
    item_type TEXT    NOT NULL CHECK (item_type IN ('document', 'project')),
    item_id   INTEGER NOT NULL,
    tag_id    INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (item_type, item_id, tag_id)
);

CREATE TABLE inbox (
    id               INTEGER PRIMARY KEY,
    original_name    TEXT    NOT NULL,
    path             TEXT    NOT NULL UNIQUE,
    sha256           TEXT    NOT NULL,
    size             INTEGER NOT NULL,
    suggested_name   TEXT,
    suggested_fields TEXT,                              -- JSON
    confidence       REAL,
    uploaded_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TABLE sessions (
    id         TEXT PRIMARY KEY,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    expires_at TEXT NOT NULL
);
