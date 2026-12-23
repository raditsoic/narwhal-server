use narwhal_hub::db::HubDb;
use narwhal_hub::routes::{build_router, AppState};
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "narwhal_hub=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://narwhal-hub.db?mode=rwc".to_string());
    let bind_addr = std::env::var("NARWHAL_BIND").unwrap_or_else(|_| "0.0.0.0:8080".to_string());

    let db = HubDb::connect(&database_url).await?;
    let app = build_router(AppState { db });

    let addr: SocketAddr = bind_addr.parse()?;
    tracing::info!("narwhal-hub listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
