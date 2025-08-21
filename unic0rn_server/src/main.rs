mod repository;
mod runner;
mod rungroups;
mod tty;
mod websocket;

use axum::{extract::ws::WebSocketUpgrade, response::IntoResponse, routing::get, Router};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing::info;
use tracing_subscriber;

use repository::Repository;
use runner::WasmRunner;
use rungroups::RunGroupManager;
use websocket::handle_websocket;

#[derive(Clone)]
pub struct AppState {
    pub repository: Arc<Repository>,
    pub runner: Arc<WasmRunner>,
    pub rungroups: Arc<RunGroupManager>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .with_line_number(true)
        .init();

    let runner = Arc::new(WasmRunner::new());
    let repository = Repository::new("./repository", runner.clone()).await?;
    
    // Load RunGroups config (or use defaults if not found)
    let rungroups = match RunGroupManager::from_config_file("unic0rn.toml") {
        Ok(manager) => {
            info!("✅ Loaded RunGroups from unic0rn.toml");
            Arc::new(manager)
        }
        Err(e) => {
            info!("⚠️ No unic0rn.toml found or invalid: {}, using defaults", e);
            Arc::new(RunGroupManager::default())
        }
    };

    let app_state = AppState {
        repository: Arc::new(repository),
        runner,
        rungroups,
    };

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/health", get(health))
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3030));
    info!("🚀 WebRunner server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(state): axum::extract::State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_websocket(socket, state))
}

async fn health() -> &'static str {
    "OK"
}
