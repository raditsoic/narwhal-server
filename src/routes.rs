use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use serde_json::json;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::db::HubDb;
use crate::models::{
    BootstrapResponse, HealthResponse, PluginListResponse, PluginManifest, SyncRequest,
    SyncResponse, SCHEMA_VERSION_V1,
};
use crate::seed::{build_today_widgets, builtin_themes, polar_night_theme};
use crate::validation::{validate_plugin_manifest, validate_sync_request, ValidationError};

#[derive(Clone)]
pub struct AppState {
    pub db: HubDb,
}

#[derive(Debug)]
pub enum ApiError {
    Validation(ValidationError),
    Database(sqlx::Error),
}

impl From<ValidationError> for ApiError {
    fn from(value: ValidationError) -> Self {
        Self::Validation(value)
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(value: sqlx::Error) -> Self {
        Self::Database(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::Validation(err) => (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": "validation_error",
                    "message": err.to_string(),
                })),
            )
                .into_response(),
            ApiError::Database(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "error": "database_error",
                    "message": err.to_string(),
                })),
            )
                .into_response(),
        }
    }
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/bootstrap", get(bootstrap))
        .route("/v1/sync", post(sync))
        .route("/v1/plugins", get(list_plugins).post(register_plugin))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "narwhal-hub".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

async fn bootstrap(State(state): State<AppState>) -> Result<Json<BootstrapResponse>, ApiError> {
    let tabs = state.db.list_tabs().await?;
    let records = state.db.list_all_records().await?;
    let widgets = build_today_widgets(&records);

    Ok(Json(BootstrapResponse {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        server_time: Utc::now(),
        active_theme: polar_night_theme(),
        themes: builtin_themes(),
        tabs,
        widgets,
    }))
}

async fn sync(
    State(state): State<AppState>,
    Json(req): Json<SyncRequest>,
) -> Result<Json<SyncResponse>, ApiError> {
    validate_sync_request(&req)?;

    let mut applied_op_ids = Vec::with_capacity(req.ops.len());
    for op in &req.ops {
        state.db.apply_sync_op(op).await?;
        applied_op_ids.push(op.op_id.clone());
    }

    let since = req.since_version.unwrap_or(0);
    let delta_records = state.db.list_records_since(since).await?;
    let all_records = state.db.list_all_records().await?;
    let latest_version = state.db.latest_version().await?;
    let widgets = build_today_widgets(&all_records);

    Ok(Json(SyncResponse {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        server_time: Utc::now(),
        applied_op_ids,
        latest_version,
        records: delta_records,
        widgets,
    }))
}

async fn list_plugins(State(state): State<AppState>) -> Result<Json<PluginListResponse>, ApiError> {
    let plugins = state.db.list_plugins().await?;
    Ok(Json(PluginListResponse {
        schema_version: SCHEMA_VERSION_V1.to_string(),
        plugins,
    }))
}

async fn register_plugin(
    State(state): State<AppState>,
    Json(manifest): Json<PluginManifest>,
) -> Result<(StatusCode, Json<PluginManifest>), ApiError> {
    validate_plugin_manifest(&manifest)?;
    state.db.upsert_plugin(&manifest).await?;
    Ok((StatusCode::CREATED, Json(manifest)))
}
