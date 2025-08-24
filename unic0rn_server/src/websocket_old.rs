use crate::AppState;
use axum::extract::ws::{Message, WebSocket};
use chrono::Utc;
use futures::{SinkExt, StreamExt};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tokio::time::Duration;
use unic0rn_data::{AppStatus, ClientMessage, ErrorCode, ServerMessage, StopReason};
use uuid::Uuid;

pub async fn handle_websocket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::channel::<ServerMessage>(100);
    let (completion_tx, mut completion_rx) = mpsc::channel::<Uuid>(100);
    let (tty_output_tx, mut tty_output_rx) = mpsc::unbounded_channel::<(Uuid, Vec<u8>)>();

    let mut subscriptions: HashSet<Uuid> = HashSet::new();
    let _metrics_subscriptions: HashSet<Uuid> = HashSet::new();
    let mut tty_subscriptions: HashSet<Uuid> = HashSet::new();

    let metrics_subs = Arc::new(RwLock::new(HashSet::<Uuid>::new()));
    let metrics_subs_for_polling = metrics_subs.clone();

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            match serde_cbor::to_vec(&msg) {
                Ok(cbor_data) => {
                    tracing::debug!("📤 WebSocket sending message: {:?}", msg);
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

    // Output polling task - polls repository for new output
    let output_subs = Arc::new(RwLock::new(HashSet::<Uuid>::new()));
    let output_subs_for_polling = output_subs.clone();
    let output_last_index = Arc::new(RwLock::new(HashMap::<Uuid, usize>::new()));
    let output_last_index_for_polling = output_last_index.clone();

    let output_task = tokio::spawn({
        let tx = tx.clone();
        let state = state.clone();
        async move {
            let mut interval = tokio::time::interval(Duration::from_millis(100)); // Poll every 100ms
            loop {
                interval.tick().await;
                let subs = output_subs_for_polling.read().await;
                for uuid in subs.iter() {
                    if let Ok(app_info) = state.repository.get_app(*uuid).await {
                        let mut last_indices = output_last_index_for_polling.write().await;
                        let last_index = last_indices.get(uuid).copied().unwrap_or(0);

                        // Send any new output lines since last index
                        for (i, output_line) in
                            app_info.output_history.iter().enumerate().skip(last_index)
                        {
                            let _ = tx
                                .send(ServerMessage::StdioOutput {
                                    uuid: *uuid,
                                    output_type: output_line.output_type.clone(),
                                    data: output_line.data.clone(),
                                })
                                .await;
                            last_indices.insert(*uuid, i + 1);
                        }
                    }
                }
            }
        }
    });

    // Metrics polling task - sends metrics every 500ms for subscribed apps
    let metrics_task = tokio::spawn({
        let tx = tx.clone();
        let state = state.clone();

        async move {
            let mut interval = tokio::time::interval(Duration::from_millis(500));
            loop {
                interval.tick().await;
                let subs = metrics_subs_for_polling.read().await;
                for uuid in subs.iter() {
                    if let Some(metrics) = state.runner.get_metrics(*uuid).await {
                        let _ = tx
                            .send(ServerMessage::ResourceMetrics {
                                uuid: *uuid,
                                metrics,
                            })
                            .await;
                    }
                }
            }
        }
    });

    let completion_task = tokio::spawn({
        let tx = tx.clone();
        let state = state.clone();
        async move {
            while let Some(uuid) = completion_rx.recv().await {
                // Unregister from RunGroups when app completes
                state.rungroups.unregister(uuid).await;
                
                // Update status to stopped
                let _ = state.repository.update_status(uuid, AppStatus::Stopped);
                let _ = tx
                    .send(ServerMessage::AppStopped {
                        uuid,
                        reason: StopReason::UserRequested, // Could be "Completed" but using existing enum
                    })
                    .await;
            }
        }
    });

    // TTY output task - handles real-time TTY output from interactive apps
    let tty_task = tokio::spawn({
        let tx = tx.clone();
        async move {
            while let Some((uuid, data)) = tty_output_rx.recv().await {
                tracing::debug!("🔌 TTY output for app {}: {} bytes", uuid, data.len());
                match tx.send(ServerMessage::TTYOutput { uuid, data }).await {
                    Ok(()) => tracing::debug!("✅ Sent TTY output to WebSocket"),
                    Err(e) => tracing::error!("❌ Failed to send TTY output: {:?}", e),
                }
            }
            tracing::warn!("⚠️ TTY output task ending");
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
                            &completion_tx,
                            &mut subscriptions,
                            &metrics_subs,
                            &output_subs,
                            &output_last_index,
                            &mut tty_subscriptions,
                            &tty_output_tx,
                        )
                        .await;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    }

    send_task.abort();
    output_task.abort();
    metrics_task.abort();
    completion_task.abort();
    tty_task.abort();

    // Don't stop apps when client disconnects - they should run in background!
    // for uuid in subscriptions {
    //     let _ = state.runner.stop_app(uuid).await;
    // }
}

async fn handle_client_message(
    msg: ClientMessage,
    state: &AppState,
    tx: &mpsc::Sender<ServerMessage>,
    completion_tx: &mpsc::Sender<Uuid>,
    subscriptions: &mut HashSet<Uuid>,
    metrics_subs: &Arc<RwLock<HashSet<Uuid>>>,
    output_subs: &Arc<RwLock<HashSet<Uuid>>>,
    output_last_index: &Arc<RwLock<HashMap<Uuid, usize>>>,
    tty_subscriptions: &mut HashSet<Uuid>,
    tty_output_tx: &mpsc::UnboundedSender<(Uuid, Vec<u8>)>,
) {
    match msg {
        ClientMessage::ListApps => {
            let apps = state.repository.list_apps().await;

            // Send app list first
            let _ = tx.send(ServerMessage::AppList(apps.clone())).await;

            // Then send output history AND subscribe to new output for running apps (for reconnects)
            for app in apps {
                if matches!(app.status, AppStatus::Running { .. }) {
                    // Subscribe to new output and metrics for this running app
                    output_subs.write().await.insert(app.metadata.uuid);
                    metrics_subs.write().await.insert(app.metadata.uuid);

                    // Set the last index to current history length to avoid resending
                    output_last_index
                        .write()
                        .await
                        .insert(app.metadata.uuid, app.output_history.len());

                    // Auto re-attach TTY for interactive Python apps on reload
                    // NOTE: We auto-attach for ALL running interactive apps to maintain their connections
                    // The UI will only initialize terminal for the selected one
                    if app.metadata.runtime_type == unic0rn_data::RuntimeType::PythonScript {
                        // ALL Python apps get TTY now (they might use input())
                        if state.runner.has_tty(app.metadata.uuid).await {
                            tracing::info!("🔌 Auto re-attaching TTY for Python app {} on reload (ALL get TTY!)", app.metadata.uuid);
                            tty_subscriptions.insert(app.metadata.uuid);
                            
                            // Update the TTY output channel to this new WebSocket's channel
                            if let Err(e) = state.runner.update_tty_output(app.metadata.uuid, tty_output_tx.clone()).await {
                                tracing::warn!("⚠️ Failed to update TTY output channel: {}", e);
                            }
                            
                            let _ = tx.send(ServerMessage::TTYAttached { uuid: app.metadata.uuid }).await;
                        }
                    }

                    // Send existing output history
                    if !app.output_history.is_empty() {
                        for output_line in &app.output_history {
                            let _ = tx
                                .send(ServerMessage::StdioOutput {
                                    uuid: app.metadata.uuid,
                                    output_type: output_line.output_type.clone(),
                                    data: output_line.data.clone(),
                                })
                                .await;
                        }
                    }
                }
            }
        }

        ClientMessage::GetApp { uuid } => match state.repository.get_app(uuid).await {
            Ok(info) => {
                let _ = tx.send(ServerMessage::AppList(vec![info])).await;
            }
            Err(_) => {
                let _ = tx
                    .send(ServerMessage::Error {
                        code: ErrorCode::AppNotFound,
                        message: format!("App {} not found", uuid),
                    })
                    .await;
            }
        },

        ClientMessage::StartApp { uuid } => {
            // Clear output history when starting app fresh!
            state.repository.clear_output_history(uuid).await;
            // Also clear saved output file
            let _ = state.repository.clear_saved_output(uuid).await;

            // Subscribe to metrics and output for this app
            metrics_subs.write().await.insert(uuid);
            output_subs.write().await.insert(uuid);
            // Reset output index since we're starting fresh
            output_last_index.write().await.insert(uuid, 0);

            // Debug: Log TTY subscription status
            tracing::info!("🔍 Starting app {}, TTY attached: {}", 
                uuid, tty_subscriptions.contains(&uuid));

            // Check if this is a Python app
            let app_info = match state.repository.get_app(uuid).await {
                Ok(info) => info,
                Err(e) => {
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::AppNotFound,
                            message: e.to_string(),
                        })
                        .await;
                    return;
                }
            };

            // Check if we need to kill an app in this run group
            let run_group = app_info.metadata.run_group.clone();
            if let Some(app_to_kill) = state.rungroups.get_app_to_kill(&run_group).await {
                tracing::info!("💀 Killing app {} to make room in group {}", app_to_kill, run_group);
                
                // Stop the running app
                let _ = state.runner.stop_app(app_to_kill).await;
                state.rungroups.unregister(app_to_kill).await;
                
                // Update its status
                let _ = state.repository.update_status(app_to_kill, AppStatus::Stopped);
                
                // Notify client about the kill
                let _ = tx.send(ServerMessage::AppKilledForGroup {
                    killed_uuid: app_to_kill,
                    started_uuid: uuid,
                    group: run_group.clone(),
                }).await;
            }
            
            let storage_dir = state.repository.storage_dir(uuid);
            
            // Auto-attach TTY for ALL apps (any app might need input!)
            if !tty_subscriptions.contains(&uuid) {
                tracing::info!("🔌 Auto-attaching TTY for app {} (ALL apps get TTY now!)", uuid);
                tty_subscriptions.insert(uuid);
                let _ = tx.send(ServerMessage::TTYAttached { uuid }).await;
            }
            
            // TTY is always attached now
            let tty_tx = Some(tty_output_tx.clone());
            
            // Start based on runtime type
            let start_result = match app_info.metadata.runtime_type {
                unic0rn_data::RuntimeType::PythonScript => {
                    state
                        .runner
                        .start_python_app(
                            uuid,
                            app_info.metadata.script_name.clone().unwrap_or("app.py".to_string()),
                            storage_dir,
                            state.repository.clone(),
                            Some(completion_tx.clone()),
                            tty_tx,
                        )
                        .await
                }
                _ => {
                    // For WASM apps, get the WASM bytes
                    match state.repository.get_wasm(uuid).await {
                        Ok(wasm) => {
                            state
                                .runner
                                .start_app(
                                    uuid,
                                    wasm,
                                    storage_dir,
                                    state.repository.clone(),
                                    Some(completion_tx.clone()),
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
                    let _ = tx.send(ServerMessage::AppStarted { uuid, pid }).await;
                    
                    // Auto-attach TTY for ALL Python apps when they start
                    if let Ok(app_info) = state.repository.get_app(uuid).await {
                        if app_info.metadata.runtime_type == unic0rn_data::RuntimeType::PythonScript {
                            // ALL Python apps get TTY (they might use input())
                            if !tty_subscriptions.contains(&uuid) {
                                tracing::info!("🔌 Auto-attaching TTY for Python app {} on start (ALL get TTY!)", uuid);
                                tty_subscriptions.insert(uuid);
                                
                                // Check if TTY already exists and update output channel
                                if state.runner.has_tty(uuid).await {
                                    if let Err(e) = state.runner.update_tty_output(uuid, tty_output_tx.clone()).await {
                                        tracing::warn!("⚠️ Failed to update TTY output channel: {}", e);
                                    } else {
                                        let _ = tx.send(ServerMessage::TTYAttached { uuid }).await;
                                    }
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::InternalError,
                            message: e.to_string(),
                        })
                        .await;
                }
            }
        }

        ClientMessage::StopApp { uuid } => {
            // Always try to stop, even if we think it's not running
            let stop_result = state.runner.stop_app(uuid).await;
            
            // Unregister from RunGroups
            state.rungroups.unregister(uuid).await;

            // Unsubscribe from metrics and output
            metrics_subs.write().await.remove(&uuid);
            output_subs.write().await.remove(&uuid);

            // Always update status to stopped regardless of result
            let _ = state.repository.update_status(uuid, AppStatus::Stopped);

            // Always send stopped message so UI updates
            let _ = tx
                .send(ServerMessage::AppStopped {
                    uuid,
                    reason: StopReason::UserRequested,
                })
                .await;

            if let Err(e) = stop_result {
                tracing::warn!("Stop app {} had error but treating as stopped: {}", uuid, e);
            }
        }

        ClientMessage::AddApp { meta, wasm } => match state.repository.add_app(meta, wasm).await {
            Ok(uuid) => {
                let _ = tx.send(ServerMessage::AppAdded { uuid }).await;
            }
            Err(e) => {
                let _ = tx
                    .send(ServerMessage::Error {
                        code: ErrorCode::InternalError,
                        message: e.to_string(),
                    })
                    .await;
            }
        },
        
        ClientMessage::AddPythonApp { script_name, script_content, run_group } => {
            tracing::info!("🐍 Adding Python app: {} (RunGroup: {:?})", script_name, run_group);
            match state.repository.add_python_app_with_group(script_name, script_content, run_group).await {
                Ok(uuid) => {
                    tracing::info!("✅ Python app added with UUID: {}", uuid);
                    let _ = tx.send(ServerMessage::AppAdded { uuid }).await;
                }
                Err(e) => {
                    tracing::error!("❌ Failed to add Python app: {}", e);
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::InternalError,
                            message: format!("Failed to add Python app: {}", e),
                        })
                        .await;
                }
            }
        },

        ClientMessage::UpdateApp { uuid, wasm } => {
            match state.repository.update_app(uuid, wasm).await {
                Ok(()) => {
                    let _ = tx.send(ServerMessage::AppUpdated { uuid }).await;
                }
                Err(e) => {
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::AppNotFound,
                            message: e.to_string(),
                        })
                        .await;
                }
            }
        }

        ClientMessage::SubscribeToApp { uuid } => {
            subscriptions.insert(uuid);

            // Send output history if app is running (for reconnects/reloads)
            if let Ok(app_info) = state.repository.get_app(uuid).await {
                if matches!(app_info.status, AppStatus::Running { .. }) {
                    // Subscribe to new output and metrics for this running app
                    output_subs.write().await.insert(uuid);
                    metrics_subs.write().await.insert(uuid);

                    // Set the last index to current history length to avoid resending
                    output_last_index
                        .write()
                        .await
                        .insert(uuid, app_info.output_history.len());

                    // Auto re-attach TTY for ALL Python apps
                    if app_info.metadata.runtime_type == unic0rn_data::RuntimeType::PythonScript {
                        // ALL Python apps get TTY (they might use input())
                        if state.runner.has_tty(uuid).await {
                            tracing::info!("🔌 Auto re-attaching TTY for Python app {} on subscribe (ALL get TTY!)", uuid);
                            tty_subscriptions.insert(uuid);
                            
                            // Update the TTY output channel to this new WebSocket's channel
                            if let Err(e) = state.runner.update_tty_output(uuid, tty_output_tx.clone()).await {
                                tracing::warn!("⚠️ Failed to update TTY output channel: {}", e);
                            }
                            
                            let _ = tx.send(ServerMessage::TTYAttached { uuid }).await;
                        }
                    }

                    // Send existing output history for running apps
                    for output_line in &app_info.output_history {
                        let _ = tx
                            .send(ServerMessage::StdioOutput {
                                uuid,
                                output_type: output_line.output_type.clone(),
                                data: output_line.data.clone(),
                            })
                            .await;
                    }
                }
            }
        }

        ClientMessage::UnsubscribeFromApp { uuid } => {
            subscriptions.remove(&uuid);
        }

        // File operations
        ClientMessage::ListFiles { uuid, path } => {
            tracing::info!("📂 ListFiles request for app {} at path: {}", uuid, path);
            match state.repository.list_files_with_path(uuid, &path).await {
                Ok(files) => {
                    tracing::info!("📂 Found {} files/dirs at path {}", files.len(), path);
                    let _ = tx.send(ServerMessage::FileList { uuid, files }).await;
                }
                Err(e) => {
                    tracing::error!("❌ Failed to list files: {}", e);
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::AppNotFound,
                            message: format!("App {} not found", uuid),
                        })
                        .await;
                }
            }
        },

        ClientMessage::UploadFile {
            uuid,
            filename,
            data,
        } => match state.repository.upload_file(uuid, &filename, &data).await {
            Ok(()) => {
                let _ = tx
                    .send(ServerMessage::FileUploaded { uuid, filename })
                    .await;
            }
            Err(e) => {
                let _ = tx
                    .send(ServerMessage::Error {
                        code: ErrorCode::InternalError,
                        message: e.to_string(),
                    })
                    .await;
            }
        },

        ClientMessage::DownloadFile { uuid, filename } => {
            match state.repository.download_file(uuid, &filename).await {
                Ok(data) => {
                    let _ = tx
                        .send(ServerMessage::FileData {
                            uuid,
                            filename,
                            data,
                        })
                        .await;
                }
                Err(e) => {
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::InternalError,
                            message: e.to_string(),
                        })
                        .await;
                }
            }
        }

        ClientMessage::DeleteFile { uuid, filename } => {
            match state.repository.delete_file(uuid, &filename).await {
                Ok(()) => {
                    let _ = tx.send(ServerMessage::FileDeleted { uuid, filename }).await;
                }
                Err(e) => {
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::InternalError,
                            message: e.to_string(),
                        })
                        .await;
                }
            }
        }

        ClientMessage::CreateDir { uuid, path } => {
            // Create directory in app's storage
            if state.repository.get_app(uuid).await.is_err() {
                let _ = tx.send(ServerMessage::Error {
                    code: ErrorCode::AppNotFound,
                    message: format!("App {} not found", uuid),
                }).await;
                return;
            }
            
            // Sanitize path - remove leading slash and any parent directory references
            let safe_path = path
                .trim_start_matches('/')
                .replace("..", "")
                .replace("//", "/");
            
            let storage_dir = state.repository.storage_dir(uuid);
            let dir_path = if safe_path.is_empty() {
                storage_dir
            } else {
                storage_dir.join(&safe_path)
            };
            
            match tokio::fs::create_dir_all(&dir_path).await {
                Ok(()) => {
                    tracing::info!("📁 Created directory: {:?} for app {}", dir_path, uuid);
                    let _ = tx.send(ServerMessage::DirCreated { uuid, path: path.clone() }).await;
                }
                Err(e) => {
                    tracing::error!("❌ Failed to create directory: {}", e);
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::InternalError,
                        message: format!("Failed to create directory: {}", e),
                    }).await;
                }
            }
        }
        
        ClientMessage::DeleteDir { uuid, path } => {
            // Delete directory from app's storage
            if state.repository.get_app(uuid).await.is_err() {
                let _ = tx.send(ServerMessage::Error {
                    code: ErrorCode::AppNotFound,
                    message: format!("App {} not found", uuid),
                }).await;
                return;
            }
            
            // Sanitize path - remove leading slash and any parent directory references
            let safe_path = path
                .trim_start_matches('/')
                .replace("..", "")
                .replace("//", "/");
            
            if safe_path.is_empty() {
                let _ = tx.send(ServerMessage::Error {
                    code: ErrorCode::PermissionDenied,
                    message: "Cannot delete root storage directory".to_string(),
                }).await;
                return;
            }
            
            let storage_dir = state.repository.storage_dir(uuid);
            let dir_path = storage_dir.join(&safe_path);
            
            // Check if directory exists and is actually a directory
            match tokio::fs::metadata(&dir_path).await {
                Ok(metadata) if metadata.is_dir() => {
                    match tokio::fs::remove_dir_all(&dir_path).await {
                        Ok(()) => {
                            tracing::info!("🗑️ Deleted directory: {:?} for app {}", dir_path, uuid);
                            let _ = tx.send(ServerMessage::DirDeleted { uuid, path: path.clone() }).await;
                        }
                        Err(e) => {
                            tracing::error!("❌ Failed to delete directory: {}", e);
                            let _ = tx.send(ServerMessage::Error {
                                code: ErrorCode::InternalError,
                                message: format!("Failed to delete directory: {}", e),
                            }).await;
                        }
                    }
                }
                Ok(_) => {
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::InternalError,
                        message: "Path is not a directory".to_string(),
                    }).await;
                }
                Err(e) => {
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::InternalError,
                        message: format!("Directory not found: {}", e),
                    }).await;
                }
            }
        }

        ClientMessage::RestartApp { uuid } => {
            // Stop the app first
            let _ = state.runner.stop_app(uuid).await;
            
            // Unregister from RunGroups
            state.rungroups.unregister(uuid).await;

            // Clear output history for fresh restart
            state.repository.clear_output_history(uuid).await;
            let _ = state.repository.clear_saved_output(uuid).await;

            // Subscribe to metrics and output for this app
            metrics_subs.write().await.insert(uuid);
            output_subs.write().await.insert(uuid);
            output_last_index.write().await.insert(uuid, 0);

            // Get app info to check runtime type
            let app_info = match state.repository.get_app(uuid).await {
                Ok(info) => info,
                Err(e) => {
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::AppNotFound,
                            message: format!("App {} not found: {}", uuid, e),
                        })
                        .await;
                    return;
                }
            };

            // Check if we need to kill an app in this run group
            let run_group = app_info.metadata.run_group.clone();
            if let Some(app_to_kill) = state.rungroups.get_app_to_kill(&run_group).await {
                tracing::info!("💀 Killing app {} to make room in group {} (restart)", app_to_kill, run_group);
                
                // Stop the running app
                let _ = state.runner.stop_app(app_to_kill).await;
                state.rungroups.unregister(app_to_kill).await;
                
                // Update its status
                let _ = state.repository.update_status(app_to_kill, AppStatus::Stopped);
                
                // Notify client about the kill
                let _ = tx.send(ServerMessage::AppKilledForGroup {
                    killed_uuid: app_to_kill,
                    started_uuid: uuid,
                    group: run_group.clone(),
                }).await;
            }
            
            let storage_dir = state.repository.storage_dir(uuid);
            
            // Auto-attach TTY for ALL apps on restart
            if !tty_subscriptions.contains(&uuid) {
                tracing::info!("🔌 Auto-attaching TTY for app {} on restart (ALL apps get TTY!)", uuid);
                tty_subscriptions.insert(uuid);
                let _ = tx.send(ServerMessage::TTYAttached { uuid }).await;
            }
            
            // TTY is always attached now
            let tty_tx = Some(tty_output_tx.clone());
            
            // Restart based on runtime type
            let restart_result = match app_info.metadata.runtime_type {
                unic0rn_data::RuntimeType::PythonScript => {
                    state
                        .runner
                        .start_python_app(
                            uuid,
                            app_info.metadata.script_name.clone().unwrap_or("app.py".to_string()),
                            storage_dir,
                            state.repository.clone(),
                            Some(completion_tx.clone()),
                            tty_tx,
                        )
                        .await
                }
                _ => {
                    // For WASM apps, get the WASM bytes
                    match state.repository.get_wasm(uuid).await {
                        Ok(wasm) => {
                            
                            state
                                .runner
                                .start_app(
                                    uuid,
                                    wasm,
                                    storage_dir,
                                    state.repository.clone(),
                                    Some(completion_tx.clone()),
                                    tty_tx,
                                )
                                .await
                        }
                        Err(e) => Err(e),
                    }
                }
            };

            match restart_result {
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
                    tracing::info!("🔄 Restarted app {} with PID {}", uuid, pid);
                    let _ = tx.send(ServerMessage::AppStarted { uuid, pid }).await;
                }
                Err(e) => {
                    tracing::error!("❌ Failed to restart app {}: {}", uuid, e);
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::InternalError,
                            message: format!("Failed to restart: {}", e),
                        })
                        .await;
                }
            }
        }

        ClientMessage::DeleteApp { uuid } => {
            // Stop the app if running
            let _ = state.runner.stop_app(uuid).await;
            
            // Unregister from RunGroups
            state.rungroups.unregister(uuid).await;

            // Delete from repository
            match state.repository.delete_app(uuid).await {
                Ok(()) => {
                    tracing::info!("✅ Deleted app {}", uuid);
                }
                Err(e) => {
                    tracing::error!("❌ Failed to delete app {}: {}", uuid, e);
                }
            }

            // Send updated app list
            let _ = tx
                .send(ServerMessage::AppList(state.repository.list_apps().await))
                .await;
        }

        ClientMessage::SetMetadata { uuid, meta } => {
            match state.repository.update_metadata(uuid, meta).await {
                Ok(()) => {
                    tracing::info!("✅ Updated metadata for app {}", uuid);
                    // Send updated app info
                    if let Ok(app_info) = state.repository.get_app(uuid).await {
                        let _ = tx.send(ServerMessage::AppList(vec![app_info])).await;
                    }
                }
                Err(e) => {
                    tracing::error!("❌ Failed to update metadata for {}: {}", uuid, e);
                    let _ = tx
                        .send(ServerMessage::Error {
                            code: ErrorCode::InternalError,
                            message: format!("Failed to update metadata: {}", e),
                        })
                        .await;
                }
            }
        }

        ClientMessage::ClearOutput { uuid } => {
            // Clear both output history and saved file
            state.repository.clear_output_history(uuid).await;
            let _ = state.repository.clear_saved_output(uuid).await;
            tracing::debug!("🧹 Cleared output for app {}", uuid);
        }

        // TTY operations
        ClientMessage::AttachTTY { uuid } => {
            tracing::info!("🔌 Attaching TTY to app {} (client #{})", uuid, tty_subscriptions.len() + 1);
            
            // Check if app is running and has TTY support
            let has_tty = state.runner.has_tty(uuid).await;
            
            if has_tty {
                tty_subscriptions.insert(uuid);
                
                // Update the TTY output channel to this WebSocket's channel
                if let Err(e) = state.runner.update_tty_output(uuid, tty_output_tx.clone()).await {
                    tracing::warn!("⚠️ Failed to update TTY output channel: {}", e);
                }
                
                let _ = tx.send(ServerMessage::TTYAttached { uuid }).await;
                tracing::info!("✅ TTY successfully attached for app {}", uuid);
            } else {
                tracing::warn!("⚠️ App {} doesn't have TTY support or not running", uuid);
                let _ = tx.send(ServerMessage::TTYError { 
                    uuid, 
                    message: "App not running with TTY support".to_string() 
                }).await;
            }
        }

        ClientMessage::DetachTTY { uuid } => {
            tracing::info!("🔌 Detaching TTY from app {}", uuid);
            tty_subscriptions.remove(&uuid);
            
            let _ = tx.send(ServerMessage::TTYDetached { uuid }).await;
        }

        ClientMessage::TTYInput { uuid, data } => {
            tracing::debug!("🔌 TTY input for app {}: {} bytes", uuid, data.len());
            
            // Send input to the running app
            if let Err(e) = state.runner.send_tty_input(uuid, &data).await {
                tracing::error!("❌ Failed to send TTY input to app {}: {}", uuid, e);
                let _ = tx.send(ServerMessage::TTYError { 
                    uuid, 
                    message: format!("Failed to send input: {}", e) 
                }).await;
            }
        }

        ClientMessage::TTYResize { uuid, cols, rows } => {
            tracing::debug!("🔌 TTY resize for app {}: {}x{}", uuid, cols, rows);
            
            // For now, just log the resize event
            // TODO: Implement terminal resize handling in WASI apps
            tracing::debug!("📐 Terminal resize not yet implemented");
        }
        
        ClientMessage::SetRunGroup { uuid, group } => {
            // Update app's run group
            match state.repository.get_app(uuid).await {
                Ok(mut app_info) => {
                    app_info.metadata.run_group = group.clone();
                    if let Err(e) = state.repository.update_metadata(uuid, app_info.metadata).await {
                        tracing::error!("❌ Failed to update run group: {}", e);
                        let _ = tx.send(ServerMessage::Error {
                            code: ErrorCode::InternalError,
                            message: format!("Failed to update run group: {}", e),
                        }).await;
                    } else {
                        tracing::info!("✅ App {} assigned to run group {}", uuid, group);
                        // Send updated app info
                        if let Ok(updated_info) = state.repository.get_app(uuid).await {
                            let _ = tx.send(ServerMessage::AppList(vec![updated_info])).await;
                        }
                    }
                }
                Err(e) => {
                    let _ = tx.send(ServerMessage::Error {
                        code: ErrorCode::AppNotFound,
                        message: format!("App {} not found: {}", uuid, e),
                    }).await;
                }
            }
        }
        
        ClientMessage::ListRunGroups => {
            // Send list of available run groups with their status
            let groups = state.rungroups.get_group_info().await;
            let _ = tx.send(ServerMessage::RunGroupList { groups }).await;
        }
    }
}
