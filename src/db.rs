use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{sqlite::SqliteConnectOptions, Row, SqlitePool};
use std::str::FromStr;

use crate::models::{PluginManifest, RecordAudit, StorageRecord, SyncOp, SyncOpKind, TabConfig};
use crate::seed::{default_plugins, default_tabs, initial_seed_records};

#[derive(Clone)]
pub struct HubDb {
    pool: SqlitePool,
}

impl HubDb {
    pub async fn connect(database_url: &str) -> Result<Self, sqlx::Error> {
        let options = SqliteConnectOptions::from_str(database_url)?.create_if_missing(true);
        let pool = SqlitePool::connect_with(options).await?;
        let db = Self { pool };
        db.migrate_and_seed().await?;
        Ok(db)
    }

    pub async fn migrate_and_seed(&self) -> Result<(), sqlx::Error> {
        sqlx::migrate!("./migrations").run(&self.pool).await?;

        // Seed tabs if empty
        let tab_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tabs")
            .fetch_one(&self.pool)
            .await?;
        if tab_count == 0 {
            for tab in default_tabs() {
                sqlx::query(
                    "INSERT INTO tabs (id, label, icon, sort_order, badge_count) VALUES (?1, ?2, ?3, ?4, ?5)",
                )
                .bind(&tab.id)
                .bind(&tab.label)
                .bind(&tab.icon)
                .bind(tab.order)
                .bind(tab.badge_count)
                .execute(&self.pool)
                .await?;
            }
        }

        // Seed built-in plugins if empty
        let plugin_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM plugins")
            .fetch_one(&self.pool)
            .await?;
        if plugin_count == 0 {
            for manifest in default_plugins() {
                self.upsert_plugin(&manifest).await?;
            }
        }

        // Seed initial Today widget records if empty
        let record_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM records")
            .fetch_one(&self.pool)
            .await?;
        if record_count == 0 {
            for (plugin_id, collection, item_id, payload) in initial_seed_records() {
                self.upsert_record(plugin_id, collection, item_id, payload, "system:seed")
                    .await?;
            }
        }

        Ok(())
    }

    pub async fn list_tabs(&self) -> Result<Vec<TabConfig>, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT id, label, icon, sort_order, badge_count FROM tabs ORDER BY sort_order ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| TabConfig {
                id: r.get("id"),
                label: r.get("label"),
                icon: r.get("icon"),
                order: r.get("sort_order"),
                badge_count: r.get("badge_count"),
            })
            .collect())
    }

    pub async fn upsert_plugin(&self, manifest: &PluginManifest) -> Result<(), sqlx::Error> {
        let now = Utc::now().to_rfc3339();
        let manifest_json = serde_json::to_string(manifest).expect("manifest serializes");
        let runtime = serde_json::to_value(&manifest.runtime)
            .ok()
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "sdui_remote".to_string());

        sqlx::query(
            r#"
            INSERT INTO plugins (plugin_id, name, version, runtime, manifest_json, enabled, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?6)
            ON CONFLICT(plugin_id) DO UPDATE SET
                name = excluded.name,
                version = excluded.version,
                runtime = excluded.runtime,
                manifest_json = excluded.manifest_json,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&manifest.id)
        .bind(&manifest.name)
        .bind(&manifest.version)
        .bind(&runtime)
        .bind(&manifest_json)
        .bind(&now)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn list_plugins(&self) -> Result<Vec<PluginManifest>, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT manifest_json FROM plugins WHERE enabled = 1 ORDER BY created_at ASC, plugin_id ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut manifests = Vec::with_capacity(rows.len());
        for row in rows {
            let raw: String = row.get("manifest_json");
            if let Ok(parsed) = serde_json::from_str::<PluginManifest>(&raw) {
                manifests.push(parsed);
            }
        }
        Ok(manifests)
    }

    pub async fn apply_sync_op(&self, op: &SyncOp) -> Result<StorageRecord, sqlx::Error> {
        match op.op {
            SyncOpKind::Delete => {
                self.soft_delete_record(&op.plugin_id, &op.collection, &op.item_id, &op.actor)
                    .await
            }
            SyncOpKind::Upsert => {
                self.upsert_record(
                    &op.plugin_id,
                    &op.collection,
                    &op.item_id,
                    op.payload.clone(),
                    &op.actor,
                )
                .await
            }
            SyncOpKind::PluginOp => {
                // Merge patch fields onto existing record payload so actions like
                // toggle_habit / toggle_priority preserve label, order, meta, etc.
                let existing = self
                    .get_record(&op.plugin_id, &op.collection, &op.item_id)
                    .await?;
                let merged = match (existing.map(|r| r.payload), &op.payload) {
                    (Some(Value::Object(mut base)), Value::Object(patch)) => {
                        for (k, v) in patch {
                            base.insert(k.clone(), v.clone());
                        }
                        Value::Object(base)
                    }
                    _ => op.payload.clone(),
                };
                self.upsert_record(
                    &op.plugin_id,
                    &op.collection,
                    &op.item_id,
                    merged,
                    &op.actor,
                )
                .await
            }
        }
    }

    pub async fn get_record(
        &self,
        plugin_id: &str,
        collection: &str,
        item_id: &str,
    ) -> Result<Option<StorageRecord>, sqlx::Error> {
        let row = sqlx::query(
            r#"
            SELECT plugin_id, collection, item_id, payload, actor, version, updated_at, deleted_at
            FROM records
            WHERE plugin_id = ?1 AND collection = ?2 AND item_id = ?3
            "#,
        )
        .bind(plugin_id)
        .bind(collection)
        .bind(item_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(row_to_storage_record))
    }

    pub async fn upsert_record(
        &self,
        plugin_id: &str,
        collection: &str,
        item_id: &str,
        payload: Value,
        actor: &str,
    ) -> Result<StorageRecord, sqlx::Error> {
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        let next_payload_str = serde_json::to_string(&payload).expect("payload serializes");

        let mut tx = self.pool.begin().await?;

        let existing = sqlx::query(
            "SELECT payload, version FROM records WHERE plugin_id = ?1 AND collection = ?2 AND item_id = ?3",
        )
        .bind(plugin_id)
        .bind(collection)
        .bind(item_id)
        .fetch_optional(&mut *tx)
        .await?;

        let (prev_payload_str, next_version) = match existing {
            Some(row) => {
                let prev: String = row.get("payload");
                let ver: i64 = row.get("version");
                (Some(prev), ver + 1)
            }
            None => (None, 1),
        };

        sqlx::query(
            r#"
            INSERT INTO records (plugin_id, collection, item_id, payload, actor, version, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL)
            ON CONFLICT(plugin_id, collection, item_id) DO UPDATE SET
                payload = excluded.payload,
                actor = excluded.actor,
                version = excluded.version,
                updated_at = excluded.updated_at,
                deleted_at = NULL
            "#,
        )
        .bind(plugin_id)
        .bind(collection)
        .bind(item_id)
        .bind(&next_payload_str)
        .bind(actor)
        .bind(next_version)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO record_audit (plugin_id, collection, item_id, actor, prev_payload, next_payload, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
        )
        .bind(plugin_id)
        .bind(collection)
        .bind(item_id)
        .bind(actor)
        .bind(&prev_payload_str)
        .bind(&next_payload_str)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(StorageRecord {
            plugin_id: plugin_id.to_string(),
            collection: collection.to_string(),
            item_id: item_id.to_string(),
            payload,
            actor: actor.to_string(),
            version: next_version,
            updated_at: now,
            deleted_at: None,
        })
    }

    pub async fn soft_delete_record(
        &self,
        plugin_id: &str,
        collection: &str,
        item_id: &str,
        actor: &str,
    ) -> Result<StorageRecord, sqlx::Error> {
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        let mut tx = self.pool.begin().await?;

        let existing = sqlx::query(
            "SELECT payload, version FROM records WHERE plugin_id = ?1 AND collection = ?2 AND item_id = ?3",
        )
        .bind(plugin_id)
        .bind(collection)
        .bind(item_id)
        .fetch_optional(&mut *tx)
        .await?;

        let (prev_payload_str, next_version) = match existing {
            Some(row) => {
                let prev: String = row.get("payload");
                let ver: i64 = row.get("version");
                (Some(prev), ver + 1)
            }
            None => (None, 1),
        };

        let tombstone = serde_json::json!({ "_deleted": true });
        let tombstone_str = serde_json::to_string(&tombstone).expect("tombstone serializes");

        sqlx::query(
            r#"
            INSERT INTO records (plugin_id, collection, item_id, payload, actor, version, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)
            ON CONFLICT(plugin_id, collection, item_id) DO UPDATE SET
                actor = excluded.actor,
                version = excluded.version,
                updated_at = excluded.updated_at,
                deleted_at = excluded.deleted_at
            "#,
        )
        .bind(plugin_id)
        .bind(collection)
        .bind(item_id)
        .bind(&tombstone_str)
        .bind(actor)
        .bind(next_version)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO record_audit (plugin_id, collection, item_id, actor, prev_payload, next_payload, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
        )
        .bind(plugin_id)
        .bind(collection)
        .bind(item_id)
        .bind(actor)
        .bind(&prev_payload_str)
        .bind(&tombstone_str)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(StorageRecord {
            plugin_id: plugin_id.to_string(),
            collection: collection.to_string(),
            item_id: item_id.to_string(),
            payload: tombstone,
            actor: actor.to_string(),
            version: next_version,
            updated_at: now,
            deleted_at: Some(now),
        })
    }

    pub async fn list_all_records(&self) -> Result<Vec<StorageRecord>, sqlx::Error> {
        let rows = sqlx::query(
            r#"
            SELECT plugin_id, collection, item_id, payload, actor, version, updated_at, deleted_at
            FROM records
            ORDER BY plugin_id ASC, collection ASC, item_id ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(row_to_storage_record).collect())
    }

    pub async fn list_records_since(
        &self,
        since_version: i64,
    ) -> Result<Vec<StorageRecord>, sqlx::Error> {
        let rows = sqlx::query(
            r#"
            SELECT plugin_id, collection, item_id, payload, actor, version, updated_at, deleted_at
            FROM records
            WHERE version > ?1
            ORDER BY version ASC
            "#,
        )
        .bind(since_version)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(row_to_storage_record).collect())
    }

    pub async fn latest_version(&self) -> Result<i64, sqlx::Error> {
        let ver: Option<i64> = sqlx::query_scalar("SELECT MAX(version) FROM records")
            .fetch_one(&self.pool)
            .await?;
        Ok(ver.unwrap_or(0))
    }

    pub async fn list_audit_for_item(
        &self,
        plugin_id: &str,
        collection: &str,
        item_id: &str,
    ) -> Result<Vec<RecordAudit>, sqlx::Error> {
        let rows = sqlx::query(
            r#"
            SELECT audit_id, plugin_id, collection, item_id, actor, prev_payload, next_payload, created_at
            FROM record_audit
            WHERE plugin_id = ?1 AND collection = ?2 AND item_id = ?3
            ORDER BY audit_id ASC
            "#,
        )
        .bind(plugin_id)
        .bind(collection)
        .bind(item_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let prev: Option<String> = r.get("prev_payload");
                let next: String = r.get("next_payload");
                let created_raw: String = r.get("created_at");
                RecordAudit {
                    audit_id: r.get("audit_id"),
                    plugin_id: r.get("plugin_id"),
                    collection: r.get("collection"),
                    item_id: r.get("item_id"),
                    actor: r.get("actor"),
                    prev_payload: prev.and_then(|s| serde_json::from_str(&s).ok()),
                    next_payload: serde_json::from_str(&next).unwrap_or(Value::Null),
                    created_at: DateTime::parse_from_rfc3339(&created_raw)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                }
            })
            .collect())
    }
}

fn row_to_storage_record(r: sqlx::sqlite::SqliteRow) -> StorageRecord {
    let payload_raw: String = r.get("payload");
    let updated_raw: String = r.get("updated_at");
    let deleted_raw: Option<String> = r.get("deleted_at");

    StorageRecord {
        plugin_id: r.get("plugin_id"),
        collection: r.get("collection"),
        item_id: r.get("item_id"),
        payload: serde_json::from_str(&payload_raw).unwrap_or(Value::Null),
        actor: r.get("actor"),
        version: r.get("version"),
        updated_at: DateTime::parse_from_rfc3339(&updated_raw)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now()),
        deleted_at: deleted_raw.and_then(|s| {
            DateTime::parse_from_rfc3339(&s)
                .ok()
                .map(|dt| dt.with_timezone(&Utc))
        }),
    }
}
