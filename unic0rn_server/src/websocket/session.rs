use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};
use std::collections::{HashMap, HashSet};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::Duration;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::AppState;
use super::subscription_manager::SubscriptionManager;
use unic0rn_data::{AppStatus, ClientMessage, ServerMessage, StopReason};

pub struct WebSocketSession {
    pub subscriptions: SubscriptionManager,
    pub attached_tty: HashSet<Uuid>,
    pub active_tasks: Vec<JoinHandle<()>>,
    pub completion_tx: mpsc::Sender<Uuid>,
    pub tty_output_tx: mpsc::UnboundedSender<(Uuid, Vec<u8>)>,
}

impl WebSocketSession {
    pub fn new(
        completion_tx: mpsc::Sender<Uuid>,
        tty_output_tx: mpsc::UnboundedSender<(Uuid, Vec<u8>)>,
    ) -> Self {
        Self {
            subscriptions: SubscriptionManager::new(),
            attached_tty: HashSet::new(),
            active_tasks: Vec::new(),
            completion_tx,
            tty_output_tx,
        }
    }
    
    pub async fn cleanup(&mut self) {
        // Abort all active tasks
        for task in self.active_tasks.drain(..) {
            task.abort();
        }
        
        // Clear subscriptions
        self.subscriptions.clear().await;
        
        // Clear TTY attachments
        self.attached_tty.clear();
    }
}

pub async fn handle_websocket(socket: WebSocket, state: AppState) {
    let (sender, mut receiver) = socket.split();
    let (tx, rx) = mpsc::channel::<ServerMessage>(100);
    let (completion_tx, mut completion_rx) = mpsc::channel::<Uuid>(100);
    let (tty_output_tx, mut tty_output_rx) = mpsc::unbounded_channel::<(Uuid, Vec<u8>)>();
    
    let mut session = WebSocketSession::new(completion_tx.clone(), tty_output_tx.clone());
    
    // Register this WebSocket session with the RestartManager for notifications
    state.restart_manager.register_ws_session(tx.clone()).await;
    
    // Task to send messages from channel to WebSocket
    let send_task = tokio::spawn({
        let mut sender = sender;
        let mut rx = rx;
        async move {
            while let Some(msg) = rx.recv().await {
                if let Ok(binary) = serde_cbor::to_vec(&msg) {
                    if sender.send(Message::Binary(binary)).await.is_err() {
                        break;
                    }
                }
            }
        }
    });
    
    // Completion task - handles app completion events and triggers auto-restart
    let completion_task = tokio::spawn({
        let tx = tx.clone();
        let state = state.clone();
        async move {
            while let Some(uuid) = completion_rx.recv().await {
                // Unregister from RunGroups when app completes
                state.rungroups.unregister(uuid).await;
                
                // Determine stop reason (TODO: track actual reason from runner)
                // For now, assume normal exit unless explicitly stopped by user
                let stop_reason = StopReason::NormalExit; // App completed normally
                
                // Update status to stopped
                let _ = state.repository.update_status(uuid, AppStatus::Stopped);
                let _ = tx.send(ServerMessage::AppStopped {
                    uuid,
                    reason: stop_reason.clone(),
                }).await;
                
                // Trigger restart manager to check if app should be restarted
                let restart_state = state.clone();
                tokio::spawn(async move {
                    restart_state.restart_manager.handle_app_completion(
                        uuid,
                        stop_reason,
                        restart_state.repository.clone(),
                        restart_state.runner.clone(),
                        restart_state.rungroups.clone(),
                    ).await;
                });
            }
        }
    });
    
    // TTY output task - handles real-time TTY output
    let tty_task = tokio::spawn({
        let tx = tx.clone();
        async move {
            while let Some((uuid, data)) = tty_output_rx.recv().await {
                debug!("🔌 TTY output for app {}: {} bytes", uuid, data.len());
                match tx.send(ServerMessage::TTYOutput { uuid, data }).await {
                    Ok(()) => debug!("✅ Sent TTY output to WebSocket"),
                    Err(e) => error!("❌ Failed to send TTY output: {:?}", e),
                }
            }
            warn!("⚠️ TTY output task ending");
        }
    });
    
    // Output polling task
    let output_task = tokio::spawn({
        let tx = tx.clone();
        let state = state.clone();
        let subscriptions = session.subscriptions.output_subscriptions.clone();
        async move {
            let mut interval = tokio::time::interval(Duration::from_millis(100));
            let mut last_indices = HashMap::<Uuid, usize>::new();
            
            loop {
                interval.tick().await;
                let subs = subscriptions.read().await;
                for uuid in subs.iter() {
                    if let Ok(app_info) = state.repository.get_app(*uuid).await {
                        let last_index = last_indices.get(uuid).copied().unwrap_or(0);
                        
                        // Send new output lines
                        for (i, output_line) in app_info.output_history.iter().enumerate().skip(last_index) {
                            let _ = tx.send(ServerMessage::StdioOutput {
                                uuid: *uuid,
                                output_type: output_line.output_type.clone(),
                                data: output_line.data.clone(),
                            }).await;
                            last_indices.insert(*uuid, i + 1);
                        }
                    }
                }
            }
        }
    });
    
    // Metrics polling task
    let metrics_task = tokio::spawn({
        let tx = tx.clone();
        let state = state.clone();
        let subscriptions = session.subscriptions.metrics_subscriptions.clone();
        async move {
            let mut interval = tokio::time::interval(Duration::from_millis(500));
            loop {
                interval.tick().await;
                let subs = subscriptions.read().await;
                for uuid in subs.iter() {
                    if let Some(metrics) = state.runner.get_metrics(*uuid).await {
                        let _ = tx.send(ServerMessage::ResourceMetrics {
                            uuid: *uuid,
                            metrics,
                        }).await;
                    }
                }
            }
        }
    });
    
    // Handle incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Binary(bytes)) => {
                match serde_cbor::from_slice::<ClientMessage>(&bytes) {
                    Ok(client_msg) => {
                        debug!("📥 Received: {:?}", client_msg);
                        
                        if let Some(response) = super::route_message(client_msg, &mut session, &state).await {
                            if tx.send(response).await.is_err() {
                                error!("Failed to send response");
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        error!("Failed to deserialize message: {}", e);
                        let error_msg = ServerMessage::Error {
                            code: unic0rn_data::ErrorCode::InternalError,
                            message: format!("Invalid message format: {}", e),
                        };
                        if tx.send(error_msg).await.is_err() {
                            break;
                        }
                    }
                }
            }
            Ok(Message::Close(_)) => {
                info!("Client disconnected");
                break;
            }
            Ok(Message::Ping(data)) => {
                // Pong is handled automatically by axum
                debug!("Received ping: {:?}", data);
            }
            Ok(Message::Pong(data)) => {
                debug!("Received pong: {:?}", data);
            }
            Ok(Message::Text(text)) => {
                warn!("Received unexpected text message: {}", text);
            }
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
        }
    }
    
    // Cleanup
    session.cleanup().await;
    send_task.abort();
    completion_task.abort();
    tty_task.abort();
    output_task.abort();
    metrics_task.abort();
    info!("WebSocket connection closed");
}