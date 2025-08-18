use axum::extract::ws::{WebSocket, Message};
use tokio::sync::mpsc;
use futures::{SinkExt, StreamExt};
use uuid::Uuid;
use tracing::{info, error, warn};
use std::collections::HashSet;
use unic0rn_data::{
    ServerMessage, ClientMessage, AppStatus, OutputType, 
    StopReason, ErrorCode, AppError, AppInfo
};
use chrono::Utc;
use crate::AppState;

pub async fn handle_websocket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::channel::<ServerMessage>(100);
    let (output_tx, mut output_rx) = mpsc::channel::<(Uuid, OutputType, Vec<u8>)>(100);
    let (completion_tx, mut completion_rx) = mpsc::channel::<Uuid>(100);
    
    let mut subscriptions: HashSet<Uuid> = HashSet::new();
    
    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            match serde_cbor::to_vec(&msg) {
                Ok(cbor_data) => {
                    tracing::info!("📤 WebSocket sending message: {:?}", msg);
                    if let Err(e) = sender.send(Message::Binary(cbor_data)).await {
                        tracing::error!("❌ WebSocket send failed: {}", e);
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!("❌ CBOR serialization failed: {}", e);
                }
            }
        }
    });
    
    let output_task = tokio::spawn({
        let tx = tx.clone();
        async move {
            while let Some((uuid, output_type, data)) = output_rx.recv().await {
                tracing::info!("📡 Sending StdioOutput to client: {} bytes for app {}", data.len(), uuid);
                let _ = tx.send(ServerMessage::StdioOutput {
                    uuid,
                    output_type,
                    data,
                }).await;
            }
        }
    });
    
    let completion_task = tokio::spawn({
        let tx = tx.clone();
        let state = state.clone();
        async move {
            while let Some(uuid) = completion_rx.recv().await {
                // Update status to stopped
                let _ = state.repository.update_status(uuid, AppStatus::Stopped);
                let _ = tx.send(ServerMessage::AppStopped {
                    uuid,
                    reason: StopReason::UserRequested, // Could be "Completed" but using existing enum
                }).await;
            }
        }
    });

    while let Some(msg) = receiver.next().await {
        if let Ok(msg) = msg {
            match msg {
                Message::Binary(data) => {
                    if let Ok(client_msg) = serde_cbor::from_slice::<ClientMessage>(&data) {
                        handle_client_message(
                            client_msg, 
                            &state, 
                            &tx, 
                            &output_tx,
                            &completion_tx,
                            &mut subscriptions
                        ).await;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    }

    send_task.abort();
    output_task.abort();
    completion_task.abort();
    
    for uuid in subscriptions {
        let _ = state.runner.stop_app(uuid).await;
    }
}

async fn handle_client_message(
    msg: ClientMessage,
    state: &AppState,
    tx: &mpsc::Sender<ServerMessage>,
    output_tx: &mpsc::Sender<(Uuid, OutputType, Vec<u8>)>,
    completion_tx: &mpsc::Sender<Uuid>,
    subscriptions: &mut HashSet<Uuid>,
) {
    match msg {
        ClientMessage::ListApps => {
            let apps = state.repository.list_apps().await;
            let _ = tx.send(ServerMessage::AppList(apps)).await;
        }
        
        ClientMessage::GetApp { uuid } => {
            match state.repository.get_app(uuid).await {
                Ok(info) => {
                    let _ = tx.send(ServerMessage::AppList(vec![info])).await;
                }
                Err(_) => {
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::AppNotFound,
                        message: format!("App {} not found", uuid),
                    }).await;
                }
            }
        }
        
        ClientMessage::StartApp { uuid } => {
            match state.repository.get_wasm(uuid).await {
                Ok(wasm) => {
                    let (app_tx, mut app_rx) = mpsc::channel::<(OutputType, Vec<u8>)>(100);
                    let output_tx = output_tx.clone();
                    
                    tokio::spawn(async move {
                        while let Some((output_type, data)) = app_rx.recv().await {
                            tracing::info!("🔄 Bridge forwarding output: {} bytes for app {}", data.len(), uuid);
                            let _ = output_tx.send((uuid, output_type, data)).await;
                        }
                    });
                    
                    match state.runner.start_app(uuid, wasm, app_tx, Some(completion_tx.clone())).await {
                        Ok(pid) => {
                            let _ = state.repository.update_status(
                                uuid, 
                                AppStatus::Running { pid, started_at: Utc::now() }
                            );
                            let _ = tx.send(ServerMessage::AppStarted { uuid, pid }).await;
                        }
                        Err(e) => {
                            let _ = tx.send(ServerMessage::Error {
                                code: ErrorCode::InternalError,
                                message: e.to_string(),
                            }).await;
                        }
                    }
                }
                Err(e) => {
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::AppNotFound,
                        message: e.to_string(),
                    }).await;
                }
            }
        }
        
        ClientMessage::StopApp { uuid } => {
            match state.runner.stop_app(uuid).await {
                Ok(()) => {
                    let _ = state.repository.update_status(uuid, AppStatus::Stopped);
                    let _ = tx.send(ServerMessage::AppStopped {
                        uuid,
                        reason: StopReason::UserRequested,
                    }).await;
                }
                Err(e) => {
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::AppNotRunning,
                        message: e.to_string(),
                    }).await;
                }
            }
        }
        
        ClientMessage::AddApp { meta, wasm } => {
            match state.repository.add_app(meta, wasm).await {
                Ok(uuid) => {
                    let _ = tx.send(ServerMessage::AppAdded { uuid }).await;
                }
                Err(e) => {
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::InternalError,
                        message: e.to_string(),
                    }).await;
                }
            }
        }
        
        ClientMessage::UpdateApp { uuid, wasm } => {
            match state.repository.update_app(uuid, wasm).await {
                Ok(()) => {
                    let _ = tx.send(ServerMessage::AppUpdated { uuid }).await;
                }
                Err(e) => {
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::AppNotFound,
                        message: e.to_string(),
                    }).await;
                }
            }
        }
        
        ClientMessage::SubscribeToApp { uuid } => {
            subscriptions.insert(uuid);
        }
        
        ClientMessage::UnsubscribeFromApp { uuid } => {
            subscriptions.remove(&uuid);
        }
        
        _ => {
            warn!("Unhandled message type");
        }
    }
}