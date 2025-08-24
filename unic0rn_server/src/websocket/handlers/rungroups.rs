use tracing::info;
use uuid::Uuid;

use crate::AppState;
use crate::websocket::session::WebSocketSession;
use unic0rn_data::{ErrorCode, ServerMessage};

pub async fn set_run_group(
    uuid: Uuid,
    group: String,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    // Get current app metadata
    match state.repository.get_app(uuid).await {
        Ok(mut info) => {
            info.metadata.run_group = group.clone();
            
            // Update metadata
            match state.repository.update_metadata(uuid, info.metadata).await {
                Ok(_) => {
                    info!("🏃 Set run group for app {} to {}", uuid, group);
                    // No RunGroupSet message, just return updated metadata
                    Some(ServerMessage::MetadataUpdated { uuid })
                }
                Err(e) => Some(ServerMessage::Error {
                    code: ErrorCode::InternalError,
                    message: e.to_string(),
                }),
            }
        }
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::AppNotFound,
            message: e.to_string(),
        }),
    }
}

pub async fn list_run_groups(
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    let groups = state.rungroups.get_group_info().await;
    info!("📋 Listing {} run groups", groups.len());
    Some(ServerMessage::RunGroupList { groups })
}