-- 0007: point-in-time tables (architecture 6.3; R-710, R-711; ST-33):
-- payloads, fetches, records, documents, features, universe_snapshots,
-- text_models.
-- Store what was received, when it was received, and never overwrite it
-- (S1-X13); a correction is a new row with its own timestamps (S1-R65).
-- Instants are RFC 3339 UTC with `Z`, dates `YYYY-MM-DD`.
-- Existing rows of earlier tables are kept as they are.
-- Every table has a no-update and a no-delete trigger, at the end of the file.

-- Raw response bodies, stored once under their SHA-256.
CREATE TABLE payloads (
    sha256      TEXT NOT NULL PRIMARY KEY,
    source      TEXT NOT NULL,
    request_key TEXT NOT NULL,
    received_at TEXT NOT NULL,
    body        BLOB NOT NULL
) STRICT;

-- One row per request; status 0 is a transport failure.
CREATE TABLE fetches (
    id          INTEGER PRIMARY KEY,
    source      TEXT    NOT NULL,
    request_key TEXT    NOT NULL,
    started_at  TEXT    NOT NULL,
    status      INTEGER NOT NULL CHECK (status >= 0),
    sha256      TEXT,
    error       TEXT
) STRICT;

-- Records extracted from payloads, each with the time it could be known.
CREATE TABLE records (
    id             INTEGER PRIMARY KEY,
    source         TEXT    NOT NULL,
    kind           TEXT    NOT NULL,
    external_id    TEXT    NOT NULL,
    entity         TEXT    NOT NULL,
    published_at   TEXT,
    received_at    TEXT    NOT NULL,
    available_at   TEXT    NOT NULL,
    backfilled     INTEGER NOT NULL CHECK (backfilled IN (0, 1)),
    payload_sha256 TEXT    NOT NULL,
    content_sha256 TEXT    NOT NULL,
    fields_json    TEXT    NOT NULL,
    UNIQUE (source, kind, external_id, content_sha256)
) STRICT;

-- Sanitised text of a record, one per record and sanitiser version.
CREATE TABLE documents (
    id                INTEGER PRIMARY KEY,
    record_id         INTEGER NOT NULL REFERENCES records (id),
    sanitizer_version INTEGER NOT NULL,
    text              TEXT    NOT NULL,
    text_sha256       TEXT    NOT NULL,
    truncated         INTEGER NOT NULL CHECK (truncated IN (0, 1)),
    duplicate_of      INTEGER REFERENCES documents (id),
    stale             INTEGER CHECK (stale IN (0, 1)),
    available_at      TEXT    NOT NULL,
    computed_at       TEXT    NOT NULL,
    UNIQUE (record_id, sanitizer_version)
) STRICT;

-- Derived point-in-time features; a restatement is a new row.
CREATE TABLE features (
    id            INTEGER PRIMARY KEY,
    entity        TEXT    NOT NULL,
    name          TEXT    NOT NULL,
    version       INTEGER NOT NULL,
    period        TEXT    NOT NULL,
    value         REAL    NOT NULL,
    available_at  TEXT    NOT NULL,
    computed_at   TEXT    NOT NULL,
    inputs_sha256 TEXT    NOT NULL,
    UNIQUE (entity, name, version, period, inputs_sha256)
) STRICT;

-- The tradable universe as known on each date.
CREATE TABLE universe_snapshots (
    date     TEXT    NOT NULL,
    symbol   TEXT    NOT NULL,
    kind     TEXT    NOT NULL CHECK (kind IN ('etf', 'stock')),
    tradable INTEGER NOT NULL CHECK (tradable IN (0, 1)),
    PRIMARY KEY (date, symbol)
) STRICT;

-- Fitted text models, one per name, version and fit end date.
CREATE TABLE text_models (
    id             INTEGER PRIMARY KEY,
    name           TEXT    NOT NULL,
    version        INTEGER NOT NULL,
    fitted_through TEXT    NOT NULL,
    params_json    TEXT    NOT NULL,
    body_json      TEXT    NOT NULL,
    n_articles     INTEGER NOT NULL CHECK (n_articles >= 0),
    created_at     TEXT    NOT NULL,
    UNIQUE (name, version, fitted_through)
) STRICT;

CREATE TRIGGER payloads_no_update BEFORE UPDATE ON payloads
BEGIN
    SELECT RAISE(ABORT, 'payloads is append-only');
END;

CREATE TRIGGER payloads_no_delete BEFORE DELETE ON payloads
BEGIN
    SELECT RAISE(ABORT, 'payloads is append-only');
END;

CREATE TRIGGER fetches_no_update BEFORE UPDATE ON fetches
BEGIN
    SELECT RAISE(ABORT, 'fetches is append-only');
END;

CREATE TRIGGER fetches_no_delete BEFORE DELETE ON fetches
BEGIN
    SELECT RAISE(ABORT, 'fetches is append-only');
END;

CREATE TRIGGER records_no_update BEFORE UPDATE ON records
BEGIN
    SELECT RAISE(ABORT, 'records is append-only');
END;

CREATE TRIGGER records_no_delete BEFORE DELETE ON records
BEGIN
    SELECT RAISE(ABORT, 'records is append-only');
END;

CREATE TRIGGER documents_no_update BEFORE UPDATE ON documents
BEGIN
    SELECT RAISE(ABORT, 'documents is append-only');
END;

CREATE TRIGGER documents_no_delete BEFORE DELETE ON documents
BEGIN
    SELECT RAISE(ABORT, 'documents is append-only');
END;

CREATE TRIGGER features_no_update BEFORE UPDATE ON features
BEGIN
    SELECT RAISE(ABORT, 'features is append-only');
END;

CREATE TRIGGER features_no_delete BEFORE DELETE ON features
BEGIN
    SELECT RAISE(ABORT, 'features is append-only');
END;

CREATE TRIGGER universe_snapshots_no_update BEFORE UPDATE ON universe_snapshots
BEGIN
    SELECT RAISE(ABORT, 'universe_snapshots is append-only');
END;

CREATE TRIGGER universe_snapshots_no_delete BEFORE DELETE ON universe_snapshots
BEGIN
    SELECT RAISE(ABORT, 'universe_snapshots is append-only');
END;

CREATE TRIGGER text_models_no_update BEFORE UPDATE ON text_models
BEGIN
    SELECT RAISE(ABORT, 'text_models is append-only');
END;

CREATE TRIGGER text_models_no_delete BEFORE DELETE ON text_models
BEGIN
    SELECT RAISE(ABORT, 'text_models is append-only');
END;
