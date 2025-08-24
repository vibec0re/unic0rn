use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::AppState;
use crate::websocket::session::WebSocketSession;
use unic0rn_data::{ErrorCode, ServerMessage};

pub async fn attach_tty(
    uuid: Uuid,
    session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    if session.attached_tty.contains(&uuid) {
        debug!("Already attached to TTY for app: {}", uuid);
        return None;
    }
    
    session.attached_tty.insert(uuid);
    info!("🔌 Attached to TTY for app: {}", uuid);
    
    // Update the runner with the TTY output channel
    if state.runner.has_tty(uuid).await {
        if let Err(e) = state.runner.update_tty_output(uuid, session.tty_output_tx.clone()).await {
            warn!("⚠️ Failed to update TTY output channel: {}", e);
        }
    }
    
    Some(ServerMessage::TTYAttached { uuid })
}

pub async fn detach_tty(
    uuid: Uuid,
    session: &mut WebSocketSession,
    _state: &AppState,
) -> Option<ServerMessage> {
    if session.attached_tty.remove(&uuid) {
        info!("🔌 Detached from TTY for app: {}", uuid);
        Some(ServerMessage::TTYDetached { uuid })
    } else {
        debug!("Not attached to TTY for app: {}", uuid);
        None
    }
}

pub async fn tty_input(
    uuid: Uuid,
    data: Vec<u8>,
    session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    if !session.attached_tty.contains(&uuid) {
        warn!("Cannot send TTY input - not attached to app: {}", uuid);
        return Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: "Not attached to TTY".to_string(),
        });
    }
    
    match state.runner.send_tty_input(uuid, &data).await {
        Ok(_) => {
            debug!("⌨️ Sent TTY input to app: {}", uuid);
            None
        }
        Err(e) => {
            error!("Failed to send TTY input: {}", e);
            Some(ServerMessage::Error {
                code: ErrorCode::InternalError,
                message: e.to_string(),
            })
        }
    }
}

pub async fn tty_resize(
    uuid: Uuid,
    cols: u16,
    rows: u16,
    session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    if !session.attached_tty.contains(&uuid) {
        return None;
    }
    
    // TODO: Implement resize_tty in runner
    debug!("📐 TTY resize requested for app {} to {}x{}", uuid, cols, rows);
    None
}