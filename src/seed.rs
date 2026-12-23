use chrono::Utc;
use serde_json::{json, Value};

use crate::models::{
    CaptureMatch, CaptureRule, PluginActionDef, PluginAuthor, PluginManifest, PluginPermissions,
    PluginRuntime, PluginTrigger, PluginWidgetDef, SduiAction, SduiBadge, SduiNode, SduiPayload,
    SemanticTokens, StorageRecord, TabConfig, ThemeConfig, ThemeLayout, ThemeMode, ThemeTokens,
    Tone, SCHEMA_VERSION_V1,
};

pub fn semantic_tokens() -> SemanticTokens {
    SemanticTokens {
        success: "#34D399".to_string(),
        warning: "#FBBF24".to_string(),
        alert: "#F87171".to_string(),
        on_light_tag_ink: "#0F1B2D".to_string(),
    }
}

pub fn polar_night_theme() -> ThemeConfig {
    ThemeConfig {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        id: "polar-night".to_string(),
        name: "Polar Night".to_string(),
        mode: ThemeMode::Dark,
        layout: ThemeLayout {
            mode: "stream".to_string(),
            columns: 1,
            density: "comfortable".to_string(),
            dock_slots: vec!["today".to_string(), "read".to_string(), "spend".to_string()],
        },
        tokens: ThemeTokens {
            bg: "#000000".to_string(),
            surface: "#0D1117".to_string(),
            divider: "#21262D".to_string(),
            ctrl: "#5E6773".to_string(),
            ink: "#F0F6FC".to_string(),
            muted: "#8B949E".to_string(),
            accent: "#5EEAD4".to_string(),
            accent_text: "#5EEAD4".to_string(),
            tusk: "#E2C799".to_string(),
            tusk_text: "#E2C799".to_string(),
            radius_card_dp: 4,
            radius_control_dp: 4,
            font_mono: "IBM Plex Mono".to_string(),
            font_sans: "IBM Plex Sans".to_string(),
        },
        semantic: semantic_tokens(),
    }
}

pub fn deep_sea_theme() -> ThemeConfig {
    ThemeConfig {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        id: "deep-sea".to_string(),
        name: "Deep Sea".to_string(),
        mode: ThemeMode::Dark,
        layout: ThemeLayout {
            mode: "stream".to_string(),
            columns: 1,
            density: "comfortable".to_string(),
            dock_slots: vec!["today".to_string(), "read".to_string(), "spend".to_string()],
        },
        tokens: ThemeTokens {
            bg: "#0B1220".to_string(),
            surface: "#131E32".to_string(),
            divider: "#1F304D".to_string(),
            ctrl: "#5B7294".to_string(),
            ink: "#E6EDF5".to_string(),
            muted: "#8B9EB7".to_string(),
            accent: "#38BDF8".to_string(),
            accent_text: "#38BDF8".to_string(),
            tusk: "#F5C77E".to_string(),
            tusk_text: "#F5C77E".to_string(),
            radius_card_dp: 4,
            radius_control_dp: 4,
            font_mono: "IBM Plex Mono".to_string(),
            font_sans: "IBM Plex Sans".to_string(),
        },
        semantic: semantic_tokens(),
    }
}

pub fn iceberg_theme() -> ThemeConfig {
    ThemeConfig {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        id: "iceberg".to_string(),
        name: "Iceberg".to_string(),
        mode: ThemeMode::Light,
        layout: ThemeLayout {
            mode: "stream".to_string(),
            columns: 1,
            density: "comfortable".to_string(),
            dock_slots: vec!["today".to_string(), "read".to_string(), "spend".to_string()],
        },
        tokens: ThemeTokens {
            bg: "#F3F6FA".to_string(),
            surface: "#FFFFFF".to_string(),
            divider: "#DCE4EE".to_string(),
            ctrl: "#5C6F89".to_string(),
            ink: "#0F1B2D".to_string(),
            muted: "#5C6F89".to_string(),
            accent: "#0284C7".to_string(),
            accent_text: "#0369A1".to_string(),
            tusk: "#D97706".to_string(),
            tusk_text: "#92400E".to_string(),
            radius_card_dp: 4,
            radius_control_dp: 4,
            font_mono: "IBM Plex Mono".to_string(),
            font_sans: "IBM Plex Sans".to_string(),
        },
        semantic: semantic_tokens(),
    }
}

pub fn builtin_themes() -> Vec<ThemeConfig> {
    vec![polar_night_theme(), deep_sea_theme(), iceberg_theme()]
}

pub fn default_tabs() -> Vec<TabConfig> {
    vec![
        TabConfig {
            id: "today".to_string(),
            label: "today".to_string(),
            icon: "today".to_string(),
            order: 0,
            badge_count: Some(2),
        },
        TabConfig {
            id: "read".to_string(),
            label: "read".to_string(),
            icon: "read".to_string(),
            order: 1,
            badge_count: Some(3),
        },
        TabConfig {
            id: "spend".to_string(),
            label: "spend".to_string(),
            icon: "spend".to_string(),
            order: 2,
            badge_count: None,
        },
    ]
}

pub fn default_plugins() -> Vec<PluginManifest> {
    vec![
        PluginManifest {
            schema_version: SCHEMA_VERSION_V1.to_string(),
            id: "commute_checker".to_string(),
            name: "Commute Checker".to_string(),
            version: "0.1.0".to_string(),
            runtime: PluginRuntime::SduiRemote,
            author: PluginAuthor {
                author_type: "human".to_string(),
                id: "owner".to_string(),
            },
            permissions: PluginPermissions {
                storage_namespaces: vec!["commute_checker".to_string()],
                triggers: vec!["cron".to_string(), "geofence".to_string()],
                network_domains: vec!["api.open-meteo.com".to_string()],
                mcp_expose: true,
                external_mcps: vec![],
            },
            capture_rules: vec![],
            triggers: vec![PluginTrigger {
                id: "morning_commute".to_string(),
                kind: "cron".to_string(),
                expr: "0 7 * * 1-5".to_string(),
                action: "refresh_commute".to_string(),
            }],
            widgets: vec![PluginWidgetDef {
                id: "commute_card".to_string(),
                title: "commute".to_string(),
                tab_id: "today".to_string(),
                default_span: 2,
                refresh_sec: 300,
            }],
            actions: vec![PluginActionDef {
                id: "refresh_commute".to_string(),
                mutates: false,
                requires_approval: false,
            }],
        },
        PluginManifest {
            schema_version: SCHEMA_VERSION_V1.to_string(),
            id: "personal_ops".to_string(),
            name: "Personal Ops".to_string(),
            version: "0.1.0".to_string(),
            runtime: PluginRuntime::SduiRemote,
            author: PluginAuthor {
                author_type: "human".to_string(),
                id: "owner".to_string(),
            },
            permissions: PluginPermissions {
                storage_namespaces: vec!["personal_ops".to_string()],
                triggers: vec!["cron".to_string()],
                network_domains: vec![],
                mcp_expose: true,
                external_mcps: vec!["calendar".to_string()],
            },
            capture_rules: vec![CaptureRule {
                id: "plain_task".to_string(),
                matcher: CaptureMatch {
                    kind: "text".to_string(),
                    regex: Some("^.+$".to_string()),
                },
                priority: 10,
                mode: "suggest".to_string(),
                action: "add_priority".to_string(),
            }],
            triggers: vec![],
            widgets: vec![PluginWidgetDef {
                id: "actionable_brief".to_string(),
                title: "actionable brief".to_string(),
                tab_id: "today".to_string(),
                default_span: 2,
                refresh_sec: 120,
            }],
            actions: vec![
                PluginActionDef {
                    id: "toggle_priority".to_string(),
                    mutates: true,
                    requires_approval: false,
                },
                PluginActionDef {
                    id: "add_priority".to_string(),
                    mutates: true,
                    requires_approval: false,
                },
            ],
        },
        PluginManifest {
            schema_version: SCHEMA_VERSION_V1.to_string(),
            id: "minimal_habits".to_string(),
            name: "Minimal Habit Bar".to_string(),
            version: "0.1.0".to_string(),
            runtime: PluginRuntime::SduiRemote,
            author: PluginAuthor {
                author_type: "human".to_string(),
                id: "owner".to_string(),
            },
            permissions: PluginPermissions {
                storage_namespaces: vec!["minimal_habits".to_string()],
                triggers: vec!["cron".to_string()],
                network_domains: vec![],
                mcp_expose: true,
                external_mcps: vec![],
            },
            capture_rules: vec![],
            triggers: vec![PluginTrigger {
                id: "midnight_reset".to_string(),
                kind: "cron".to_string(),
                expr: "0 0 * * *".to_string(),
                action: "reset_daily".to_string(),
            }],
            widgets: vec![PluginWidgetDef {
                id: "habit_bar".to_string(),
                title: "floor habits (2m)".to_string(),
                tab_id: "today".to_string(),
                default_span: 2,
                refresh_sec: 60,
            }],
            actions: vec![PluginActionDef {
                id: "toggle_habit".to_string(),
                mutates: true,
                requires_approval: false,
            }],
        },
    ]
}

/// Seed records: `(plugin_id, collection, item_id, payload)`
pub fn initial_seed_records() -> Vec<(&'static str, &'static str, &'static str, Value)> {
    vec![
        (
            "commute_checker",
            "status",
            "current",
            json!({
                "prompt": "leave now / bring rain gear",
                "prompt_tone": "warning",
                "eta_label": "eta // office",
                "eta_value": "28m",
                "eta_delta": "+6m rain",
                "meta": "24°C light rain · 78% precip · Jl. Sudirman",
                "ascii": [
                    "   .--.   ",
                    " .-(  ).  ",
                    "(___.__)  ",
                    " ' ' ' '  "
                ]
            }),
        ),
        (
            "personal_ops",
            "priorities",
            "pri_1",
            json!({
                "order": 0,
                "label": "Ship narwhal Phase 1 Rust hub + Android shell",
                "meta": "P1 · today",
                "checked": false
            }),
        ),
        (
            "personal_ops",
            "priorities",
            "pri_2",
            json!({
                "order": 1,
                "label": "Verify Polar Night & Iceberg contrast on OLED",
                "meta": "P2 · 15m",
                "checked": false
            }),
        ),
        (
            "personal_ops",
            "priorities",
            "pri_3",
            json!({
                "order": 2,
                "label": "Pay fiber internet invoice before 17:00",
                "meta": "due today",
                "checked": true
            }),
        ),
        (
            "minimal_habits",
            "habits",
            "hab_water",
            json!({ "order": 0, "label": "water", "checked": true }),
        ),
        (
            "minimal_habits",
            "habits",
            "hab_stretch",
            json!({ "order": 1, "label": "stretch", "checked": false }),
        ),
        (
            "minimal_habits",
            "habits",
            "hab_read",
            json!({ "order": 2, "label": "read 2p", "checked": false }),
        ),
        (
            "minimal_habits",
            "habits",
            "hab_walk",
            json!({ "order": 3, "label": "walk", "checked": false }),
        ),
    ]
}

pub fn build_today_widgets(records: &[StorageRecord]) -> Vec<SduiPayload> {
    let now = Utc::now();
    vec![
        build_commute_widget(records, now),
        build_personal_ops_widget(records, now),
        build_habit_bar_widget(records, now),
    ]
}

fn build_commute_widget(records: &[StorageRecord], now: chrono::DateTime<Utc>) -> SduiPayload {
    let status = records
        .iter()
        .find(|r| {
            r.plugin_id == "commute_checker"
                && r.collection == "status"
                && r.item_id == "current"
                && r.deleted_at.is_none()
        })
        .map(|r| &r.payload);

    let prompt = status
        .and_then(|v| v.get("prompt").and_then(|s| s.as_str()))
        .unwrap_or("leave now / bring rain gear");
    let eta_label = status
        .and_then(|v| v.get("eta_label").and_then(|s| s.as_str()))
        .unwrap_or("eta // office");
    let eta_value = status
        .and_then(|v| v.get("eta_value").and_then(|s| s.as_str()))
        .unwrap_or("28m");
    let eta_delta = status
        .and_then(|v| v.get("eta_delta").and_then(|s| s.as_str()))
        .unwrap_or("+6m rain");
    let meta = status
        .and_then(|v| v.get("meta").and_then(|s| s.as_str()))
        .unwrap_or("24°C light rain · 78% precip · Jl. Sudirman");
    let ascii: Vec<String> = status
        .and_then(|v| v.get("ascii").and_then(|a| a.as_array()))
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_else(|| {
            vec![
                "   .--.   ".to_string(),
                " .-(  ).  ".to_string(),
                "(___.__)  ".to_string(),
                " ' ' ' '  ".to_string(),
            ]
        });

    SduiPayload {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        plugin_id: "commute_checker".to_string(),
        widget_id: "commute_card".to_string(),
        tab_id: "today".to_string(),
        order: 0,
        generated_at: now,
        root: SduiNode::Section {
            title: "01 // commute".to_string(),
            badge: Some(SduiBadge {
                label: prompt.to_string(),
                tone: Tone::Warning,
            }),
            children: vec![SduiNode::Row {
                spacing_dp: Some(16),
                wrap: false,
                children: vec![
                    SduiNode::AsciiBlock {
                        lines: ascii,
                        tone: Tone::Accent,
                    },
                    SduiNode::Column {
                        spacing_dp: Some(4),
                        children: vec![
                            SduiNode::Metric {
                                label: eta_label.to_string(),
                                value: eta_value.to_string(),
                                delta: Some(eta_delta.to_string()),
                                tone: Tone::Tusk,
                            },
                            SduiNode::Text {
                                value: meta.to_string(),
                                style: Some("mono_meta".to_string()),
                                tone: Tone::Muted,
                            },
                        ],
                    },
                ],
            }],
        },
    }
}

fn build_personal_ops_widget(records: &[StorageRecord], now: chrono::DateTime<Utc>) -> SduiPayload {
    let mut priorities: Vec<&StorageRecord> = records
        .iter()
        .filter(|r| {
            r.plugin_id == "personal_ops" && r.collection == "priorities" && r.deleted_at.is_none()
        })
        .collect();
    priorities.sort_by_key(|r| {
        (
            r.payload
                .get("order")
                .and_then(|v| v.as_i64())
                .unwrap_or(99),
            r.item_id.clone(),
        )
    });

    let open_count = priorities
        .iter()
        .filter(|r| {
            !r.payload
                .get("checked")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
        .count();

    let items: Vec<SduiNode> = priorities
        .into_iter()
        .map(|rec| {
            let checked = rec
                .payload
                .get("checked")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let label = rec
                .payload
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or(&rec.item_id)
                .to_string();
            let meta = rec
                .payload
                .get("meta")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            SduiNode::ChecklistItem {
                id: rec.item_id.clone(),
                label,
                meta,
                checked,
                variant: None,
                action: Some(SduiAction::PluginOp {
                    plugin_id: "personal_ops".to_string(),
                    op: "toggle_priority".to_string(),
                    params: json!({
                        "collection": "priorities",
                        "item_id": rec.item_id,
                        "checked": !checked
                    }),
                    optimistic_hide: false,
                }),
            }
        })
        .collect();

    SduiPayload {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        plugin_id: "personal_ops".to_string(),
        widget_id: "actionable_brief".to_string(),
        tab_id: "today".to_string(),
        order: 1,
        generated_at: now,
        root: SduiNode::Section {
            title: "02 // actionable brief".to_string(),
            badge: Some(SduiBadge {
                label: format!("{open_count} due"),
                tone: if open_count > 0 {
                    Tone::Accent
                } else {
                    Tone::Success
                },
            }),
            children: vec![
                SduiNode::Row {
                    spacing_dp: Some(8),
                    wrap: true,
                    children: vec![
                        SduiNode::Badge {
                            label: "09:30 design sync".to_string(),
                            tone: Tone::Tusk,
                        },
                        SduiNode::Badge {
                            label: "14:00 rust hub review".to_string(),
                            tone: Tone::Default,
                        },
                        SduiNode::Badge {
                            label: "invoice due 17:00".to_string(),
                            tone: Tone::Alert,
                        },
                    ],
                },
                SduiNode::List {
                    density: Some("compact".to_string()),
                    items,
                },
            ],
        },
    }
}

fn build_habit_bar_widget(records: &[StorageRecord], now: chrono::DateTime<Utc>) -> SduiPayload {
    let mut habits: Vec<&StorageRecord> = records
        .iter()
        .filter(|r| {
            r.plugin_id == "minimal_habits" && r.collection == "habits" && r.deleted_at.is_none()
        })
        .collect();
    habits.sort_by_key(|r| {
        (
            r.payload
                .get("order")
                .and_then(|v| v.as_i64())
                .unwrap_or(99),
            r.item_id.clone(),
        )
    });

    let total = habits.len();
    let done = habits
        .iter()
        .filter(|r| {
            r.payload
                .get("checked")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
        .count();

    let chips: Vec<SduiNode> = habits
        .into_iter()
        .map(|rec| {
            let checked = rec
                .payload
                .get("checked")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let label = rec
                .payload
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or(&rec.item_id)
                .to_string();

            SduiNode::ChecklistItem {
                id: rec.item_id.clone(),
                label,
                meta: None,
                checked,
                variant: Some("chip".to_string()),
                action: Some(SduiAction::PluginOp {
                    plugin_id: "minimal_habits".to_string(),
                    op: "toggle_habit".to_string(),
                    params: json!({
                        "collection": "habits",
                        "item_id": rec.item_id,
                        "checked": !checked
                    }),
                    optimistic_hide: false,
                }),
            }
        })
        .collect();

    SduiPayload {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        plugin_id: "minimal_habits".to_string(),
        widget_id: "habit_bar".to_string(),
        tab_id: "today".to_string(),
        order: 2,
        generated_at: now,
        root: SduiNode::Section {
            title: "03 // floor habits (2m)".to_string(),
            badge: Some(SduiBadge {
                label: format!("{done}/{total} done"),
                tone: if done == total && total > 0 {
                    Tone::Success
                } else {
                    Tone::Muted
                },
            }),
            children: vec![SduiNode::Row {
                spacing_dp: Some(8),
                wrap: true,
                children: chips,
            }],
        },
    }
}
