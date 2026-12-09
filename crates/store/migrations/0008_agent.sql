-- 0008: agent tables (architecture 6.3; R-712; ST-33): bundles, model_calls,
-- proposals.
-- Store what was received and never overwrite it (S1-X13); a proposal is
-- written once per agent, session and seed (D-157).
-- Instants are RFC 3339 UTC with `Z`, dates `YYYY-MM-DD`.
-- Existing rows of earlier tables are kept as they are.
-- Every table has a no-update and a no-delete trigger, at the end of the file.
-- No foreign keys: a hash column may name a bundle not stored (D-171).

-- Context bundles sent to the model, stored once under their SHA-256.
-- `body` is BLOB so it is kept byte for byte.
CREATE TABLE bundles (
    sha256     TEXT    NOT NULL PRIMARY KEY,
    agent_id   TEXT    NOT NULL,
    session    TEXT    NOT NULL,
    cut_at     TEXT    NOT NULL,
    created_at TEXT    NOT NULL,
    version    INTEGER NOT NULL,
    body       BLOB    NOT NULL
) STRICT;

-- One row per model request and its reply.
CREATE TABLE model_calls (
    id                INTEGER PRIMARY KEY,
    agent_id          TEXT    NOT NULL,
    session           TEXT    NOT NULL,
    seed              INTEGER NOT NULL,
    turn              INTEGER NOT NULL CHECK (turn >= 0),
    bundle_sha256     TEXT    NOT NULL,
    prompt_sha256     TEXT    NOT NULL,
    request_json      TEXT    NOT NULL,
    response_json     TEXT,
    status            TEXT    NOT NULL
        CHECK (status IN ('ok', 'http_error', 'timeout', 'malformed')),
    prompt_tokens     INTEGER NOT NULL CHECK (prompt_tokens >= 0),
    completion_tokens INTEGER NOT NULL CHECK (completion_tokens >= 0),
    latency_ms        INTEGER NOT NULL CHECK (latency_ms >= 0),
    created_at        TEXT    NOT NULL
) STRICT;

-- One proposal per agent, session and seed.
CREATE TABLE proposals (
    id               INTEGER PRIMARY KEY,
    agent_id         TEXT    NOT NULL,
    session          TEXT    NOT NULL,
    seed             INTEGER NOT NULL,
    bundle_sha256    TEXT    NOT NULL,
    status           TEXT    NOT NULL CHECK (status IN ('valid', 'invalid', 'error')),
    reason           TEXT,
    allocation_json  TEXT,
    allocatable_json TEXT    NOT NULL,
    created_at       TEXT    NOT NULL,
    UNIQUE (agent_id, session, seed)
) STRICT;

CREATE TRIGGER bundles_no_update BEFORE UPDATE ON bundles
BEGIN
    SELECT RAISE(ABORT, 'bundles is append-only');
END;

CREATE TRIGGER bundles_no_delete BEFORE DELETE ON bundles
BEGIN
    SELECT RAISE(ABORT, 'bundles is append-only');
END;

CREATE TRIGGER model_calls_no_update BEFORE UPDATE ON model_calls
BEGIN
    SELECT RAISE(ABORT, 'model_calls is append-only');
END;

CREATE TRIGGER model_calls_no_delete BEFORE DELETE ON model_calls
BEGIN
    SELECT RAISE(ABORT, 'model_calls is append-only');
END;

CREATE TRIGGER proposals_no_update BEFORE UPDATE ON proposals
BEGIN
    SELECT RAISE(ABORT, 'proposals is append-only');
END;

CREATE TRIGGER proposals_no_delete BEFORE DELETE ON proposals
BEGIN
    SELECT RAISE(ABORT, 'proposals is append-only');
END;
