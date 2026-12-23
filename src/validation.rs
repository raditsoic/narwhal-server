use thiserror::Error;

use crate::models::{
    PluginManifest, SduiNode, SduiPayload, SyncRequest, ThemeConfig, SCHEMA_VERSION_V1,
};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("unsupported schema_version '{0}'; expected '{SCHEMA_VERSION_V1}'")]
    UnsupportedSchemaVersion(String),
    #[error("invalid identifier '{field}': '{value}'")]
    InvalidIdentifier { field: &'static str, value: String },
    #[error("invalid hex color for '{field}': '{value}'")]
    InvalidHexColor { field: &'static str, value: String },
    #[error("missing required field: {0}")]
    MissingField(&'static str),
    #[error("invalid version string '{0}'; expected MAJOR.MINOR.PATCH")]
    InvalidVersion(String),
    #[error("SDUI tree exceeded max nesting depth ({0})")]
    MaxDepthExceeded(usize),
}

pub fn is_valid_hex_color(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

pub fn is_valid_plugin_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() < 2 || bytes.len() > 49 {
        return false;
    }
    bytes[0].is_ascii_lowercase()
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
}

pub fn is_valid_semver(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

pub fn validate_theme(theme: &ThemeConfig) -> Result<(), ValidationError> {
    if theme.schema_version != SCHEMA_VERSION_V1 {
        return Err(ValidationError::UnsupportedSchemaVersion(
            theme.schema_version.clone(),
        ));
    }
    if theme.id.trim().is_empty() {
        return Err(ValidationError::MissingField("id"));
    }
    if theme.name.trim().is_empty() {
        return Err(ValidationError::MissingField("name"));
    }
    if theme.layout.dock_slots.is_empty() {
        return Err(ValidationError::MissingField("layout.dock_slots"));
    }

    let color_fields = [
        ("tokens.bg", &theme.tokens.bg),
        ("tokens.surface", &theme.tokens.surface),
        ("tokens.divider", &theme.tokens.divider),
        ("tokens.ctrl", &theme.tokens.ctrl),
        ("tokens.ink", &theme.tokens.ink),
        ("tokens.muted", &theme.tokens.muted),
        ("tokens.accent", &theme.tokens.accent),
        ("tokens.accent_text", &theme.tokens.accent_text),
        ("tokens.tusk", &theme.tokens.tusk),
        ("tokens.tusk_text", &theme.tokens.tusk_text),
        ("semantic.success", &theme.semantic.success),
        ("semantic.warning", &theme.semantic.warning),
        ("semantic.alert", &theme.semantic.alert),
        (
            "semantic.on_light_tag_ink",
            &theme.semantic.on_light_tag_ink,
        ),
    ];

    for (field, value) in color_fields {
        if !is_valid_hex_color(value) {
            return Err(ValidationError::InvalidHexColor {
                field,
                value: value.clone(),
            });
        }
    }

    Ok(())
}

pub fn validate_plugin_manifest(manifest: &PluginManifest) -> Result<(), ValidationError> {
    if manifest.schema_version != SCHEMA_VERSION_V1 {
        return Err(ValidationError::UnsupportedSchemaVersion(
            manifest.schema_version.clone(),
        ));
    }
    if !is_valid_plugin_id(&manifest.id) {
        return Err(ValidationError::InvalidIdentifier {
            field: "id",
            value: manifest.id.clone(),
        });
    }
    if manifest.name.trim().is_empty() {
        return Err(ValidationError::MissingField("name"));
    }
    if !is_valid_semver(&manifest.version) {
        return Err(ValidationError::InvalidVersion(manifest.version.clone()));
    }
    if manifest.author.id.trim().is_empty() {
        return Err(ValidationError::MissingField("author.id"));
    }
    if manifest.author.author_type != "human" && manifest.author.author_type != "agent" {
        return Err(ValidationError::InvalidIdentifier {
            field: "author.type",
            value: manifest.author.author_type.clone(),
        });
    }
    if manifest.permissions.storage_namespaces.is_empty() {
        return Err(ValidationError::MissingField(
            "permissions.storage_namespaces",
        ));
    }
    Ok(())
}

const MAX_SDUI_DEPTH: usize = 16;

pub fn validate_sdui_payload(payload: &SduiPayload) -> Result<(), ValidationError> {
    if payload.schema_version != SCHEMA_VERSION_V1 {
        return Err(ValidationError::UnsupportedSchemaVersion(
            payload.schema_version.clone(),
        ));
    }
    if payload.plugin_id.trim().is_empty() {
        return Err(ValidationError::MissingField("plugin_id"));
    }
    if payload.widget_id.trim().is_empty() {
        return Err(ValidationError::MissingField("widget_id"));
    }
    if payload.tab_id.trim().is_empty() {
        return Err(ValidationError::MissingField("tab_id"));
    }
    validate_sdui_node(&payload.root, 0)
}

fn validate_sdui_node(node: &SduiNode, depth: usize) -> Result<(), ValidationError> {
    if depth > MAX_SDUI_DEPTH {
        return Err(ValidationError::MaxDepthExceeded(MAX_SDUI_DEPTH));
    }
    match node {
        SduiNode::Card { children, .. }
        | SduiNode::Section { children, .. }
        | SduiNode::Column { children, .. }
        | SduiNode::Row { children, .. } => {
            for child in children {
                validate_sdui_node(child, depth + 1)?;
            }
        }
        SduiNode::List { items, .. } => {
            for item in items {
                validate_sdui_node(item, depth + 1)?;
            }
        }
        SduiNode::Button { label, .. } if label.trim().is_empty() => {
            return Err(ValidationError::MissingField("button.label"));
        }
        SduiNode::ChecklistItem { id, label, .. } => {
            if id.trim().is_empty() {
                return Err(ValidationError::MissingField("checklist_item.id"));
            }
            if label.trim().is_empty() {
                return Err(ValidationError::MissingField("checklist_item.label"));
            }
        }
        _ => {}
    }
    Ok(())
}

pub fn validate_sync_request(req: &SyncRequest) -> Result<(), ValidationError> {
    if req.schema_version != SCHEMA_VERSION_V1 {
        return Err(ValidationError::UnsupportedSchemaVersion(
            req.schema_version.clone(),
        ));
    }
    if req.client_id.trim().is_empty() {
        return Err(ValidationError::MissingField("client_id"));
    }
    for op in &req.ops {
        if op.op_id.trim().is_empty() {
            return Err(ValidationError::MissingField("ops[].op_id"));
        }
        if op.plugin_id.trim().is_empty() {
            return Err(ValidationError::MissingField("ops[].plugin_id"));
        }
        if op.collection.trim().is_empty() {
            return Err(ValidationError::MissingField("ops[].collection"));
        }
        if op.item_id.trim().is_empty() {
            return Err(ValidationError::MissingField("ops[].item_id"));
        }
        if op.actor.trim().is_empty() {
            return Err(ValidationError::MissingField("ops[].actor"));
        }
    }
    Ok(())
}
