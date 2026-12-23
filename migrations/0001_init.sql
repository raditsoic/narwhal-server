-- SQLite migration (default local dev database)
-- Mirrors backend/migrations/postgres/0001_init.sql

CREATE TABLE IF NOT EXISTS records (
    plugin_id   TEXT    NOT NULL,
    collection  TEXT    NOT NULL,
    item_id     TEXT    NOT NULL,
    payload     TEXT    NOT NULL, -- JSON text
    actor       TEXT    NOT NULL, -- 'human' | 'agent:<name>' | 'trigger:<id>'
    version     INTEGER NOT NULL DEFAULT 1,
    updated_at  TEXT    NOT NULL, -- RFC3339 UTC timestamp
    deleted_at  TEXT    NULL,
    PRIMARY KEY (plugin_id, collection, item_id)
);

CREATE INDEX IF NOT EXISTS idx_records_plugin_collection
    ON records (plugin_id, collection);

CREATE INDEX IF NOT EXISTS idx_records_version
    ON records (version);

CREATE TABLE IF NOT EXISTS record_audit (
    audit_id     INTEGER PRIMARY KEY AUTOINCREMENT,
    plugin_id    TEXT    NOT NULL,
    collection   TEXT    NOT NULL,
    item_id      TEXT    NOT NULL,
    actor        TEXT    NOT NULL,
    prev_payload TEXT    NULL,
    next_payload TEXT    NOT NULL,
    created_at   TEXT    NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_record_audit_lookup
    ON record_audit (plugin_id, collection, item_id, created_at);

CREATE TABLE IF NOT EXISTS plugins (
    plugin_id     TEXT    PRIMARY KEY,
    name          TEXT    NOT NULL,
    version       TEXT    NOT NULL,
    runtime       TEXT    NOT NULL,
    manifest_json TEXT    NOT NULL,
    enabled       INTEGER NOT NULL DEFAULT 1,
    created_at    TEXT    NOT NULL,
    updated_at    TEXT    NOT NULL
);

CREATE TABLE IF NOT EXISTS tabs (
    id          TEXT    PRIMARY KEY,
    label       TEXT    NOT NULL,
    icon        TEXT    NOT NULL,
    sort_order  INTEGER NOT NULL,
    badge_count INTEGER NULL
);
