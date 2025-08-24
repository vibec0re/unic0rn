use uuid::Uuid;
use unic0rn_data::{RuntimeSelection, ServerMessage};
use crate::{AppState, runtime_detection};
use super::super::session::WebSocketSession;

/// Update runtime selection for an app
pub async fn update_runtime(
    uuid: Uuid,
    runtime: RuntimeSelection,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    // Get app info
    let apps = state.repository.list_apps().await;
    let mut app_info = apps.into_iter()
        .find(|app| app.metadata.uuid == uuid)?;
    
    // Update runtime selection
    app_info.metadata.runtime_selection = runtime.clone();
    
    // Save updated metadata
    if let Err(e) = state.repository.set_metadata(uuid, app_info.metadata).await {
        return Some(ServerMessage::Error {
            code: unic0rn_data::ErrorCode::InternalError,
            message: format!("Failed to update runtime: {}", e),
        });
    }
    
    Some(ServerMessage::RuntimeUpdated { uuid, runtime })
}

/// List available runtimes
pub async fn list_available_runtimes(
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    // Get runtime directory from config
    let runtime_dir = &state.config.runner.runtimes;
    let runtimes = runtime_detection::get_available_runtimes(runtime_dir);
    
    Some(ServerMessage::AvailableRuntimes { runtimes })
}