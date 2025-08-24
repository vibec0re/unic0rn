use tracing::{debug, error, info};
use uuid::Uuid;

use crate::AppState;
use crate::websocket::session::WebSocketSession;
use unic0rn_data::{AppInfo, AppMetadata, ErrorCode, RuntimeType, ServerMessage};

pub async fn list_apps(
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    let apps = state.repository.list_apps().await;
    let count = apps.len();
    
    debug!("📋 Listing {} apps", count);
    
    Some(ServerMessage::AppList(apps))
}

pub async fn get_app(
    uuid: Uuid,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    match state.repository.get_app(uuid).await {
        Ok(info) => Some(ServerMessage::AppList(vec![info])),
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::AppNotFound,
            message: e.to_string(),
        }),
    }
}

pub async fn add_app(
    meta: AppMetadata,
    wasm: Vec<u8>,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    match state.repository.add_app(meta, wasm).await {
        Ok(uuid) => {
            info!("✅ Added new app: {}", uuid);
            Some(ServerMessage::AppAdded { uuid })
        }
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: e.to_string(),
        }),
    }
}

pub async fn add_python_app(
    script_name: String,
    script_content: Vec<u8>,
    run_group: Option<String>,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    match state.repository.add_python_app_with_group(
        script_name.clone(),
        script_content,
        run_group,
    ).await {
        Ok(uuid) => {
            info!("🐍 Added Python app: {}", uuid);
            Some(ServerMessage::AppAdded { uuid })
        }
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: e.to_string(),
        }),
    }
}

pub async fn update_app(
    uuid: Uuid,
    wasm: Vec<u8>,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    // Repository doesn't have update_wasm, use update_app instead
    match state.repository.update_app(uuid, wasm).await {
        Ok(_) => {
            info!("📝 Updated app: {}", uuid);
            Some(ServerMessage::AppUpdated { uuid })
        }
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: e.to_string(),
        }),
    }
}

pub async fn set_metadata(
    uuid: Uuid,
    meta: AppMetadata,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    // Repository doesn't have set_metadata, need to update via update_metadata
    match state.repository.update_metadata(uuid, meta).await {
        Ok(_) => {
            info!("📝 Updated metadata for app: {}", uuid);
            Some(ServerMessage::MetadataUpdated { uuid })
        }
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: e.to_string(),
        }),
    }
}

pub async fn clear_output(
    uuid: Uuid,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    state.repository.clear_output_history(uuid).await;
    info!("🧹 Cleared output for app: {}", uuid);
    None
}