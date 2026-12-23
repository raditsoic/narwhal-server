use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use chrono::Utc;
use http_body_util::BodyExt;
use narwhal_hub::{
    db::HubDb,
    models::{
        BootstrapResponse, HealthResponse, PluginActionDef, PluginAuthor, PluginListResponse,
        PluginManifest, PluginPermissions, PluginRuntime, PluginWidgetDef, SduiNode, SduiPayload,
        SyncOp, SyncOpKind, SyncRequest, SyncResponse, TabConfig, ThemeConfig, SCHEMA_VERSION_V1,
    },
    routes::{build_router, AppState},
    seed::builtin_themes,
    validation::{
        validate_plugin_manifest, validate_sdui_payload, validate_theme, ValidationError,
    },
};
use serde_json::json;
use tower::ServiceExt;

async fn test_state() -> AppState {
    let db = HubDb::connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite connects");
    AppState { db }
}

async fn read_json<T: serde::de::DeserializeOwned>(body: Body) -> T {
    let bytes = body.collect().await.expect("collect body").to_bytes();
    serde_json::from_slice(&bytes).expect("valid json")
}

#[test]
fn schema_fixtures_parse_and_validate() {
    let themes_raw = include_str!("../schema/fixtures/themes.json");
    let themes: Vec<ThemeConfig> = serde_json::from_str(themes_raw).expect("themes fixture parses");
    assert_eq!(themes.len(), 3);
    for t in &themes {
        validate_theme(t).expect("theme fixture validates");
    }

    let tabs_raw = include_str!("../schema/fixtures/tabs.json");
    let tabs: Vec<TabConfig> = serde_json::from_str(tabs_raw).expect("tabs fixture parses");
    assert_eq!(tabs.len(), 3);

    let plugins_raw = include_str!("../schema/fixtures/plugins.json");
    let plugins: Vec<PluginManifest> =
        serde_json::from_str(plugins_raw).expect("plugins fixture parses");
    assert_eq!(plugins.len(), 3);
    for p in &plugins {
        validate_plugin_manifest(p).expect("plugin fixture validates");
    }

    let widgets_raw = include_str!("../schema/fixtures/today-widgets.json");
    let widgets: Vec<SduiPayload> =
        serde_json::from_str(widgets_raw).expect("widgets fixture parses");
    assert_eq!(widgets.len(), 3);
    for w in &widgets {
        validate_sdui_payload(w).expect("widget fixture validates");
    }

    let sync_raw = include_str!("../schema/fixtures/sync-batch.json");
    let sync_req: SyncRequest = serde_json::from_str(sync_raw).expect("sync fixture parses");
    assert_eq!(sync_req.ops.len(), 1);
}

#[test]
fn validation_rejects_invalid_theme_and_plugin() {
    let mut bad_theme = builtin_themes().remove(0);
    bad_theme.tokens.accent = "not-a-hex".to_string();
    assert!(matches!(
        validate_theme(&bad_theme),
        Err(ValidationError::InvalidHexColor {
            field: "tokens.accent",
            ..
        })
    ));

    let bad_plugin = PluginManifest {
        schema_version: "2.0".to_string(),
        id: "read_later".to_string(),
        name: "Read Later".to_string(),
        version: "0.1.0".to_string(),
        runtime: PluginRuntime::SduiRemote,
        author: PluginAuthor {
            author_type: "human".to_string(),
            id: "owner".to_string(),
        },
        permissions: PluginPermissions {
            storage_namespaces: vec!["read_later".to_string()],
            triggers: vec![],
            network_domains: vec![],
            mcp_expose: true,
            external_mcps: vec![],
        },
        capture_rules: vec![],
        triggers: vec![],
        widgets: vec![],
        actions: vec![],
    };
    assert!(matches!(
        validate_plugin_manifest(&bad_plugin),
        Err(ValidationError::UnsupportedSchemaVersion(_))
    ));
}

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let app = build_router(test_state().await);
    let res = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: HealthResponse = read_json(res.into_body()).await;
    assert_eq!(body.status, "ok");
    assert_eq!(body.service, "narwhal-hub");
}

#[tokio::test]
async fn bootstrap_returns_polar_night_themes_tabs_and_today_widgets() {
    let app = build_router(test_state().await);
    let res = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1/bootstrap")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: BootstrapResponse = read_json(res.into_body()).await;

    assert_eq!(body.schema_version, SCHEMA_VERSION_V1);
    assert_eq!(body.active_theme.id, "polar-night");
    assert_eq!(body.active_theme.tokens.bg, "#000000");
    assert_eq!(body.active_theme.tokens.accent, "#5EEAD4");
    assert_eq!(body.active_theme.tokens.tusk, "#E2C799");
    assert_eq!(body.themes.len(), 3);
    assert_eq!(
        body.tabs.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
        vec!["today", "read", "spend"]
    );
    assert_eq!(
        body.widgets
            .iter()
            .map(|w| w.widget_id.as_str())
            .collect::<Vec<_>>(),
        vec!["commute_card", "actionable_brief", "habit_bar"]
    );
}

#[tokio::test]
async fn sync_persists_record_and_audit_and_updates_sdui_widgets() {
    let state = test_state().await;
    let app = build_router(state.clone());

    let sync_req = SyncRequest {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        client_id: "android_test_device".to_string(),
        since_version: Some(0),
        ops: vec![SyncOp {
            op_id: "op_toggle_stretch".to_string(),
            plugin_id: "minimal_habits".to_string(),
            collection: "habits".to_string(),
            item_id: "hab_stretch".to_string(),
            op: SyncOpKind::PluginOp,
            action: Some("toggle_habit".to_string()),
            actor: "human".to_string(),
            payload: json!({ "checked": true }),
            created_at: Utc::now(),
        }],
    };

    let res = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/sync")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&sync_req).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: SyncResponse = read_json(res.into_body()).await;
    assert_eq!(body.applied_op_ids, vec!["op_toggle_stretch"]);
    assert!(body.latest_version >= 2);

    // Verify record updated in DB
    let rec = state
        .db
        .get_record("minimal_habits", "habits", "hab_stretch")
        .await
        .unwrap()
        .expect("record exists");
    assert_eq!(rec.version, 2);
    assert_eq!(rec.actor, "human");
    assert_eq!(rec.payload["checked"], true);
    assert_eq!(rec.payload["label"], "stretch");

    // Verify record_audit captured seed + human mutation
    let audits = state
        .db
        .list_audit_for_item("minimal_habits", "habits", "hab_stretch")
        .await
        .unwrap();
    assert_eq!(audits.len(), 2);
    assert_eq!(audits[0].actor, "system:seed");
    assert_eq!(audits[1].actor, "human");
    assert_eq!(audits[1].prev_payload.as_ref().unwrap()["checked"], false);
    assert_eq!(audits[1].next_payload["checked"], true);

    // Verify updated SDUI widget reflects 2/4 done
    let habit_widget = body
        .widgets
        .iter()
        .find(|w| w.widget_id == "habit_bar")
        .expect("habit_bar present");
    match &habit_widget.root {
        SduiNode::Section { badge, .. } => {
            assert_eq!(badge.as_ref().unwrap().label, "2/4 done");
        }
        other => panic!("expected Section root, got {other:?}"),
    }
}

#[tokio::test]
async fn register_and_list_plugins() {
    let state = test_state().await;
    let app = build_router(state);

    let new_plugin = PluginManifest {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        id: "read_later".to_string(),
        name: "Read Later".to_string(),
        version: "0.1.0".to_string(),
        runtime: PluginRuntime::SduiRemote,
        author: PluginAuthor {
            author_type: "agent".to_string(),
            id: "orca-worker".to_string(),
        },
        permissions: PluginPermissions {
            storage_namespaces: vec!["read_later".to_string()],
            triggers: vec!["cron".to_string()],
            network_domains: vec!["*".to_string()],
            mcp_expose: true,
            external_mcps: vec![],
        },
        capture_rules: vec![],
        triggers: vec![],
        widgets: vec![PluginWidgetDef {
            id: "unread_card".to_string(),
            title: "read later".to_string(),
            tab_id: "read".to_string(),
            default_span: 2,
            refresh_sec: 300,
        }],
        actions: vec![PluginActionDef {
            id: "mark_done".to_string(),
            mutates: true,
            requires_approval: false,
        }],
    };

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/plugins")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&new_plugin).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);

    let list_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1/plugins")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_res.status(), StatusCode::OK);
    let list_body: PluginListResponse = read_json(list_res.into_body()).await;
    assert!(list_body.plugins.iter().any(|p| p.id == "read_later"));

    // Invalid plugin ID returns 400
    let mut bad_plugin = new_plugin;
    bad_plugin.id = "INVALID-ID!".to_string();
    let bad_res = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/plugins")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&bad_plugin).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_res.status(), StatusCode::BAD_REQUEST);
}
