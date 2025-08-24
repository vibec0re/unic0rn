mod handlers;
mod session;
mod subscription_manager;

pub use session::handle_websocket;

use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::AppState;
use session::WebSocketSession;
use subscription_manager::SubscriptionManager;
use unic0rn_data::{ClientMessage, ServerMessage};

/// Route incoming messages to appropriate handlers
pub async fn route_message(
    msg: ClientMessage,
    session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    match msg {
        // App lifecycle
        ClientMessage::StartApp { uuid } => {
            handlers::app_lifecycle::start_app(uuid, session, state).await
        }
        ClientMessage::StopApp { uuid } => {
            handlers::app_lifecycle::stop_app(uuid, session, state).await
        }
        ClientMessage::RestartApp { uuid } => {
            handlers::app_lifecycle::restart_app(uuid, session, state).await
        }
        ClientMessage::DeleteApp { uuid } => {
            handlers::app_lifecycle::delete_app(uuid, session, state).await
        }
        
        // App management
        ClientMessage::ListApps => {
            handlers::app_management::list_apps(session, state).await
        }
        ClientMessage::GetApp { uuid } => {
            handlers::app_management::get_app(uuid, session, state).await
        }
        ClientMessage::AddApp { meta, wasm } => {
            handlers::app_management::add_app(meta, wasm, session, state).await
        }
        ClientMessage::AddPythonApp { script_name, script_content, run_group } => {
            handlers::app_management::add_python_app(script_name, script_content, run_group, session, state).await
        }
        ClientMessage::UpdateApp { uuid, wasm } => {
            handlers::app_management::update_app(uuid, wasm, session, state).await
        }
        ClientMessage::SetMetadata { uuid, meta } => {
            handlers::app_management::set_metadata(uuid, meta, session, state).await
        }
        ClientMessage::ClearOutput { uuid } => {
            handlers::app_management::clear_output(uuid, session, state).await
        }
        
        // File operations
        ClientMessage::ListFiles { uuid, path } => {
            handlers::file_operations::list_files(uuid, Some(path), session, state).await
        }
        ClientMessage::UploadFile { uuid, filename, data } => {
            handlers::file_operations::upload_file(uuid, filename, data, false, session, state).await
        }
        ClientMessage::DownloadFile { uuid, filename } => {
            handlers::file_operations::download_file(uuid, filename, session, state).await
        }
        ClientMessage::DeleteFile { uuid, filename } => {
            handlers::file_operations::delete_file(uuid, filename, session, state).await
        }
        ClientMessage::CreateDir { uuid, path } => {
            handlers::file_operations::create_dir(uuid, path, session, state).await
        }
        ClientMessage::DeleteDir { uuid, path } => {
            handlers::file_operations::delete_dir(uuid, path, session, state).await
        }
        
        // Subscriptions
        ClientMessage::SubscribeToApp { uuid } => {
            handlers::subscriptions::subscribe_to_app(uuid, session, state).await
        }
        ClientMessage::UnsubscribeFromApp { uuid } => {
            handlers::subscriptions::unsubscribe_from_app(uuid, session, state).await
        }
        
        // TTY operations
        ClientMessage::AttachTTY { uuid } => {
            handlers::tty::attach_tty(uuid, session, state).await
        }
        ClientMessage::DetachTTY { uuid } => {
            handlers::tty::detach_tty(uuid, session, state).await
        }
        ClientMessage::TTYInput { uuid, data } => {
            handlers::tty::tty_input(uuid, data, session, state).await
        }
        ClientMessage::TTYResize { uuid, cols, rows } => {
            handlers::tty::tty_resize(uuid, cols, rows, session, state).await
        }
        
        // RunGroups
        ClientMessage::SetRunGroup { uuid, group } => {
            handlers::rungroups::set_run_group(uuid, group, session, state).await
        }
        ClientMessage::ListRunGroups => {
            handlers::rungroups::list_run_groups(session, state).await
        }
        
        // Runtime management
        ClientMessage::UpdateRuntime { uuid, runtime } => {
            handlers::runtime::update_runtime(uuid, runtime, session, state).await
        }
        ClientMessage::ListAvailableRuntimes => {
            handlers::runtime::list_available_runtimes(session, state).await
        }
    }
}