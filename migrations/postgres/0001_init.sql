-- PostgreSQL production migration
-- Unified namespaced storage, actor-tagged audit log, plugin registry, and navigation tabs

CREATE TABLE IF NOT EXISTS records (
    plugin_id   TEXT        NOT NULL,
    collection  TEXT        NOT NULL,
    item_id     TEXT        NOT NULL,
    payload     JSONB       NOT NULL,
    actor       TEXT        NOT NULL, -- 'human' | 'agent:<name>' | 'trigger:<id>'
    version     BIGINT      NOT NULL DEFAULT 1,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at  TIMESTAMPTZ NULL,
    PRIMARY KEY (plugin_id, collection, item_id)
);

CREATE INDEX IF NOT EXISTS idx_records_plugin_collection
    ON records (plugin_id, collection);

CREATE INDEX IF NOT EXISTS idx_records_version
    ON records (version);

CREATE TABLE IF NOT EXISTS record_audit (
    audit_id     BIGSERIAL   PRIMARY KEY,
    plugin_id    TEXT        NOT NULL,
    collection   TEXT        NOT NULL,
    item_id      TEXT        NOT NULL,
    actor        TEXT        NOT NULL,
    prev_payload JSONB       NULL,
    next_payload JSONB       NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_record_audit_lookup
    ON record_audit (plugin_id, collection, item_id, created_at);

CREATE TABLE IF NOT EXISTS plugins (
    plugin_id     TEXT        PRIMARY KEY,
    name          TEXT        NOT NULL,
    version       TEXT        NOT NULL,
    runtime       TEXT        NOT NULL,
    manifest_json JSONB       NOT NULL,
    enabled       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS tabs (
    id          TEXT    PRIMARY KEY,
    label       TEXT    NOT NULL,
    icon        TEXT    NOT NULL,
    sort_order  INTEGER NOT NULL,
    badge_count INTEGER NULL
);
