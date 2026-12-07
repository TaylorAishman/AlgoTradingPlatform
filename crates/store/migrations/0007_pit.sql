-- 0007: point-in-time tables (architecture 6.3; R-710, R-711; ST-33):
-- payloads, fetches, records.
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
