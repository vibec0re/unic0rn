use tracing::{debug, info};
use uuid::Uuid;

use crate::AppState;
use crate::websocket::session::WebSocketSession;
use unic0rn_data::ServerMessage;

pub async fn subscribe_to_app(
    uuid: Uuid,
    session: &mut WebSocketSession,
    _state: &AppState,
) -> Option<ServerMessage> {
    let was_subscribed_output = session.subscriptions.is_subscribed_output(&uuid).await;
    let was_subscribed_metrics = session.subscriptions.is_subscribed_metrics(&uuid).await;
    
    session.subscriptions.subscribe_output(uuid).await;
    session.subscriptions.subscribe_metrics(uuid).await;
    
    if !was_subscribed_output || !was_subscribed_metrics {
        info!("📡 Subscribed to app: {}", uuid);
        // No SubscribedToApp message in enum, just return None
        None
    } else {
        debug!("Already subscribed to app: {}", uuid);
        None
    }
}

pub async fn unsubscribe_from_app(
    uuid: Uuid,
    session: &mut WebSocketSession,
    _state: &AppState,
) -> Option<ServerMessage> {
    session.subscriptions.unsubscribe_output(&uuid).await;
    session.subscriptions.unsubscribe_metrics(&uuid).await;
    
    info!("📴 Unsubscribed from app: {}", uuid);
    // No UnsubscribedFromApp message in enum
    None
}