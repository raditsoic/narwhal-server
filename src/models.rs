use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SCHEMA_VERSION_V1: &str = "1.0";

// ---------------------------------------------------------------------------
// ThemeConfig
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemeLayout {
    pub mode: String,
    pub columns: u8,
    pub density: String,
    pub dock_slots: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemeTokens {
    pub bg: String,
    pub surface: String,
    pub divider: String,
    pub ctrl: String,
    pub ink: String,
    pub muted: String,
    pub accent: String,
    pub accent_text: String,
    pub tusk: String,
    pub tusk_text: String,
    pub radius_card_dp: u16,
    pub radius_control_dp: u16,
    pub font_mono: String,
    pub font_sans: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SemanticTokens {
    pub success: String,
    pub warning: String,
    pub alert: String,
    pub on_light_tag_ink: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemeConfig {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    pub mode: ThemeMode,
    pub layout: ThemeLayout,
    pub tokens: ThemeTokens,
    pub semantic: SemanticTokens,
}

// ---------------------------------------------------------------------------
// TabConfig (4A Customizable Bottom Tab Bar)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TabConfig {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub order: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge_count: Option<i32>,
}

// ---------------------------------------------------------------------------
// PluginManifest
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PluginRuntime {
    Builtin,
    SduiRemote,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginAuthor {
    #[serde(rename = "type")]
    pub author_type: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginPermissions {
    pub storage_namespaces: Vec<String>,
    pub triggers: Vec<String>,
    pub network_domains: Vec<String>,
    pub mcp_expose: bool,
    pub external_mcps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CaptureMatch {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regex: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CaptureRule {
    pub id: String,
    #[serde(rename = "match")]
    pub matcher: CaptureMatch,
    pub priority: i32,
    pub mode: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginTrigger {
    pub id: String,
    pub kind: String,
    pub expr: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginWidgetDef {
    pub id: String,
    pub title: String,
    #[serde(default = "default_tab_id")]
    pub tab_id: String,
    pub default_span: u8,
    pub refresh_sec: u32,
}

fn default_tab_id() -> String {
    "today".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginActionDef {
    pub id: String,
    pub mutates: bool,
    pub requires_approval: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginManifest {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub runtime: PluginRuntime,
    pub author: PluginAuthor,
    pub permissions: PluginPermissions,
    #[serde(default)]
    pub capture_rules: Vec<CaptureRule>,
    #[serde(default)]
    pub triggers: Vec<PluginTrigger>,
    #[serde(default)]
    pub widgets: Vec<PluginWidgetDef>,
    #[serde(default)]
    pub actions: Vec<PluginActionDef>,
}

// ---------------------------------------------------------------------------
// SDUI Node & Action Schema
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    #[default]
    Default,
    Muted,
    Accent,
    Tusk,
    Success,
    Warning,
    Alert,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SduiBadge {
    pub label: String,
    #[serde(default)]
    pub tone: Tone,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SduiAction {
    PluginOp {
        plugin_id: String,
        op: String,
        #[serde(default)]
        params: Value,
        #[serde(default)]
        optimistic_hide: bool,
    },
    OpenUrl {
        url: String,
    },
    OpenDetail {
        plugin_id: String,
        widget_id: String,
    },
    PrefillCapture {
        plugin_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prefix: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SduiNode {
    Card {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        variant: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        badge: Option<SduiBadge>,
        #[serde(default)]
        children: Vec<SduiNode>,
    },
    Section {
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        badge: Option<SduiBadge>,
        #[serde(default)]
        children: Vec<SduiNode>,
    },
    Column {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spacing_dp: Option<u16>,
        #[serde(default)]
        children: Vec<SduiNode>,
    },
    Row {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spacing_dp: Option<u16>,
        #[serde(default)]
        wrap: bool,
        #[serde(default)]
        children: Vec<SduiNode>,
    },
    Text {
        value: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        style: Option<String>,
        #[serde(default)]
        tone: Tone,
    },
    Metric {
        label: String,
        value: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        delta: Option<String>,
        #[serde(default)]
        tone: Tone,
    },
    Badge {
        label: String,
        #[serde(default)]
        tone: Tone,
    },
    List {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        density: Option<String>,
        #[serde(default)]
        items: Vec<SduiNode>,
    },
    ChecklistItem {
        id: String,
        label: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        meta: Option<String>,
        checked: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        variant: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        action: Option<SduiAction>,
    },
    Button {
        label: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        style: Option<String>,
        #[serde(default)]
        tone: Tone,
        action: SduiAction,
    },
    Input {
        id: String,
        placeholder: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        submit_label: Option<String>,
        action: SduiAction,
    },
    AsciiBlock {
        lines: Vec<String>,
        #[serde(default)]
        tone: Tone,
    },
    HtmlEmbed {
        html: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height_dp: Option<u16>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SduiPayload {
    pub schema_version: String,
    pub plugin_id: String,
    pub widget_id: String,
    pub tab_id: String,
    pub order: i32,
    pub generated_at: DateTime<Utc>,
    pub root: SduiNode,
}

// ---------------------------------------------------------------------------
// Unified Storage & Sync Contracts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StorageRecord {
    pub plugin_id: String,
    pub collection: String,
    pub item_id: String,
    pub payload: Value,
    pub actor: String,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecordAudit {
    pub audit_id: i64,
    pub plugin_id: String,
    pub collection: String,
    pub item_id: String,
    pub actor: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_payload: Option<Value>,
    pub next_payload: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SyncOpKind {
    Upsert,
    Delete,
    PluginOp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyncOp {
    pub op_id: String,
    pub plugin_id: String,
    pub collection: String,
    pub item_id: String,
    pub op: SyncOpKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    pub actor: String,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyncRequest {
    pub schema_version: String,
    pub client_id: String,
    #[serde(default)]
    pub since_version: Option<i64>,
    #[serde(default)]
    pub ops: Vec<SyncOp>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyncResponse {
    pub schema_version: String,
    pub server_time: DateTime<Utc>,
    pub applied_op_ids: Vec<String>,
    pub latest_version: i64,
    pub records: Vec<StorageRecord>,
    pub widgets: Vec<SduiPayload>,
}

// ---------------------------------------------------------------------------
// API Response Envelopes
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BootstrapResponse {
    pub schema_version: String,
    pub server_time: DateTime<Utc>,
    pub active_theme: ThemeConfig,
    pub themes: Vec<ThemeConfig>,
    pub tabs: Vec<TabConfig>,
    pub widgets: Vec<SduiPayload>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PluginListResponse {
    pub schema_version: String,
    pub plugins: Vec<PluginManifest>,
}
