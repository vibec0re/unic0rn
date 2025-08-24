use chrono::Utc;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::AppState;
use crate::websocket::session::WebSocketSession;
use unic0rn_data::{AppStatus, ErrorCode, RuntimeType, ServerMessage, StopReason};

pub async fn start_app(
    uuid: Uuid,
    session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    // Clear output history when starting app fresh
    state.repository.clear_output_history(uuid).await;
    let _ = state.repository.clear_saved_output(uuid).await;
    
    // Subscribe to this app
    session.subscriptions.subscribe_output(uuid).await;
    session.subscriptions.subscribe_metrics(uuid).await;
    
    info!("🚀 Starting app {}", uuid);
    
    // Get app info
    let app_info = match state.repository.get_app(uuid).await {
        Ok(info) => info,
        Err(e) => {
            return Some(ServerMessage::Error {
                code: ErrorCode::AppNotFound,
                message: e.to_string(),
            });
        }
    };
    
    // Check if we need to kill an app in this run group
    let run_group = app_info.metadata.run_group.clone();
    if let Some(app_to_kill) = state.rungroups.get_app_to_kill(&run_group).await {
        info!("💀 Killing app {} to make room in group {}", app_to_kill, run_group);
        
        // Stop the running app
        let _ = state.runner.stop_app(app_to_kill).await;
        state.rungroups.unregister(app_to_kill).await;
        
        // Update its status
        let _ = state.repository.update_status(app_to_kill, AppStatus::Stopped);
    }
    
    let storage_dir = state.repository.storage_dir(uuid);
    
    // Auto-attach TTY for apps (especially Python apps that might need input)
    session.attached_tty.insert(uuid);
    let tty_tx = Some(session.tty_output_tx.clone());
    
    // Start based on runtime type
    let start_result = match app_info.metadata.runtime_type {
        RuntimeType::PythonScript => {
            state.runner
                .start_python_app(
                    uuid,
                    app_info.metadata.script_name.clone().unwrap_or("app.py".to_string()),
                    storage_dir,
                    state.repository.clone(),
                    Some(session.completion_tx.clone()),
                    tty_tx,
                )
                .await
        }
        _ => {
            // For WASM apps, get the WASM bytes
            match state.repository.get_wasm(uuid).await {
                Ok(wasm) => {
                    state.runner
                        .start_app(
                            uuid,
                            wasm,
                            storage_dir,
                            state.repository.clone(),
                            Some(session.completion_tx.clone()),
                            tty_tx,
                        )
                        .await
                }
                Err(e) => Err(e),
            }
        }
    };
    
    match start_result {
        Ok(pid) => {
            // Register app with RunGroups
            state.rungroups.register_running(uuid, &run_group).await;
            
            let _ = state.repository.update_status(
                uuid,
                AppStatus::Running {
                    pid,
                    started_at: Utc::now(),
                },
            );
            
            Some(ServerMessage::AppStarted { uuid, pid })
        }
        Err(e) => {
            Some(ServerMessage::Error {
                code: ErrorCode::InternalError,
                message: e.to_string(),
            })
        }
    }
}

pub async fn stop_app(
    uuid: Uuid,
    session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    info!("🛑 Stopping app {}", uuid);
    
    // Unregister from RunGroups
    state.rungroups.unregister(uuid).await;
    
    match state.runner.stop_app(uuid).await {
        Ok(_) => {
            let _ = state.repository.update_status(uuid, AppStatus::Stopped);
            
            // Clean up subscriptions
            session.subscriptions.unsubscribe_output(&uuid).await;
            session.subscriptions.unsubscribe_metrics(&uuid).await;
            
            Some(ServerMessage::AppStopped { 
                uuid,
                reason: StopReason::UserRequested,
            })
        }
        Err(e) => {
            Some(ServerMessage::Error {
                code: ErrorCode::InternalError,
                message: e.to_string(),
            })
        }
    }
}

pub async fn restart_app(
    uuid: Uuid,
    session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    info!("🔄 Restarting app {}", uuid);
    
    // Stop the app first
    if let Some(stop_msg) = stop_app(uuid, session, state).await {
        match stop_msg {
            ServerMessage::AppStopped { .. } => {
                // App stopped successfully, now start it
                start_app(uuid, session, state).await
            }
            error => Some(error),
        }
    } else {
        // If stop didn't return a message, try to start anyway
        start_app(uuid, session, state).await
    }
}

pub async fn delete_app(
    uuid: Uuid,
    session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    info!("🗑️ Deleting app {}", uuid);
    
    // Stop if running
    let _ = state.runner.stop_app(uuid).await;
    state.rungroups.unregister(uuid).await;
    
    // Clean up subscriptions
    session.subscriptions.unsubscribe_output(&uuid);
    session.subscriptions.unsubscribe_metrics(&uuid);
    
    // Delete from repository
    match state.repository.delete_app(uuid).await {
        Ok(_) => {
            // No AppDeleted message in the enum, just return success via AppList
            None
        }
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: e.to_string(),
        }),
    }
}