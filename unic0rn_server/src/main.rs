mod repository;
mod runner;
mod websocket;

use axum::{
    Router,
    routing::get,
    extract::ws::WebSocketUpgrade,
    response::IntoResponse,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing::info;
use tracing_subscriber;

use repository::Repository;
use runner::WasmRunner;
use websocket::handle_websocket;

#[derive(Clone)]
pub struct AppState {
    pub repository: Arc<Repository>,
    pub runner: Arc<WasmRunner>,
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
    
    let app_state = AppState {
        repository: Arc::new(repository),
        runner,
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
