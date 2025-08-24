mod config;
mod repository;
mod restart_manager;
mod runner;  // New modular runner!
mod runner_old;  // Keep old runner temporarily for migration
mod rungroups;
mod runtime_detection;
mod streaming;
mod tty;
mod websocket;

use axum::{extract::ws::WebSocketUpgrade, response::IntoResponse, routing::get, Router};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing::info;
use tracing_subscriber;

use config::Config;
use repository::Repository;
use restart_manager::RestartManager;
use runner::WasmRunner;  // Use new modular runner!
use rungroups::RunGroupManager;
use websocket::handle_websocket;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub repository: Arc<Repository>,
    pub runner: Arc<WasmRunner>,
    pub rungroups: Arc<RunGroupManager>,
    pub restart_manager: Arc<RestartManager>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .with_line_number(true)
        .init();

    // Load configuration
    let config = Config::load()?;
    config.validate()?;
    info!("🔧 Loaded configuration from server.toml (or defaults)");
    
    let runner = Arc::new(WasmRunner::new(&config));
    let repository = Repository::new(&config.server.repository_path, runner.clone()).await?;
    
    // Create RunGroups from config
    let rungroups = Arc::new(RunGroupManager::from_config(&config.rungroups));
    info!("✅ Initialized {} RunGroups", config.rungroups.len());

    let app_state = AppState {
        config: Arc::new(config.clone()),
        repository: Arc::new(repository),
        runner,
        rungroups,
        restart_manager: Arc::new(RestartManager::new()),
    };

    let mut routes = Router::new()
        .route("/ws", get(ws_handler))
        .route("/health", get(health));
    
    // Add metrics endpoint if enabled
    if config.metrics.enable {
        routes = routes.route("/metrics", get(metrics_handler));
        info!("📊 Metrics endpoint enabled at /metrics");
    }
    
    let app = routes
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = SocketAddr::from((
        config.server.host.parse::<std::net::IpAddr>()?,
        config.server.port,
    ));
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

async fn metrics_handler() -> &'static str {
    // TODO: Implement real Prometheus metrics in Phase 5
    "# HELP unic0rn_up Server is up\n# TYPE unic0rn_up gauge\nunic0rn_up 1\n"
}
