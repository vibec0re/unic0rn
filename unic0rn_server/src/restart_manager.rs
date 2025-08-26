//! Handles app crash detection and automatic restart with exponential backoff

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{RwLock, mpsc};
use tokio::time::sleep;
use uuid::Uuid;
use tracing::{info, warn, error};
use chrono::Utc;

use unic0rn_data::{AppOptions, AppStatus, RestartPolicy, ServerMessage, StopReason};

#[derive(Debug, Clone)]
struct RestartState {
    restart_count: u32,  // Total lifetime restarts
    last_restart: Instant,
    last_backoff_ms: u64,
    consecutive_failures: u32,
    recent_restarts: Vec<Instant>,  // Track recent restart timestamps for rate limiting
}

#[derive(Clone)]
pub struct RestartManager {
    states: Arc<RwLock<HashMap<Uuid, RestartState>>>,
    // Channel to send WebSocket notifications
    ws_tx: Arc<RwLock<Vec<mpsc::Sender<ServerMessage>>>>,
    // Channel to send TTY output  
    tty_txs: Arc<RwLock<HashMap<Uuid, mpsc::UnboundedSender<(Uuid, Vec<u8>)>>>>,
    // Completion channels for auto-restart apps
    completion_txs: Arc<RwLock<HashMap<Uuid, mpsc::Sender<Uuid>>>>,
}

impl RestartManager {
    pub fn new() -> Self {
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
            ws_tx: Arc::new(RwLock::new(Vec::new())),
            tty_txs: Arc::new(RwLock::new(HashMap::new())),
            completion_txs: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Register a completion channel for an app
    pub async fn register_completion(&self, uuid: Uuid, tx: mpsc::Sender<Uuid>) {
        let mut txs = self.completion_txs.write().await;
        txs.insert(uuid, tx);
    }
    
    /// Register a WebSocket session for notifications
    pub async fn register_ws_session(&self, tx: mpsc::Sender<ServerMessage>) {
        let mut sessions = self.ws_tx.write().await;
        sessions.push(tx);
    }
    
    /// Register a TTY output channel for an app
    pub async fn register_tty(&self, uuid: Uuid, tx: mpsc::UnboundedSender<(Uuid, Vec<u8>)>) {
        let mut ttys = self.tty_txs.write().await;
        ttys.insert(uuid, tx);
    }
    
    /// Broadcast a message to all connected WebSocket sessions
    async fn broadcast_message(&self, msg: ServerMessage) {
        let sessions = self.ws_tx.read().await;
        let mut dead_sessions = Vec::new();
        
        for (idx, tx) in sessions.iter().enumerate() {
            if tx.send(msg.clone()).await.is_err() {
                dead_sessions.push(idx);
            }
        }
        
        // Clean up dead sessions
        if !dead_sessions.is_empty() {
            drop(sessions);
            let mut sessions = self.ws_tx.write().await;
            for idx in dead_sessions.iter().rev() {
                sessions.swap_remove(*idx);
            }
        }
    }
    
    /// Check if app should be restarted based on policy and stop reason
    pub async fn should_restart(
        &self,
        uuid: Uuid,
        options: &AppOptions,
        stop_reason: &StopReason,
    ) -> bool {
        // Check if auto-restart is enabled (overrides policy for normal exits)
        if options.auto_restart {
            // Auto-restart is enabled - restart unless user explicitly stopped it
            if matches!(stop_reason, StopReason::UserRequested) {
                return false;
            }
            // For auto-restart, we restart on ALL other reasons (success, crash, timeout, etc)
            info!("🔄 Auto-restart enabled for app {}, will restart", uuid);
        } else {
            // Check restart policy normally
            let should_restart = match options.restart_policy {
                RestartPolicy::Never => false,
                RestartPolicy::OnFailure => matches!(stop_reason, StopReason::Crashed(_)),
                RestartPolicy::Always => true,
                RestartPolicy::Unless => !matches!(stop_reason, StopReason::UserRequested),
            };
            
            if !should_restart {
                return false;
            }
        }
        
        // Check for rapid restart rate limiting (e.g., 10 restarts in 5 seconds)
        let states = self.states.read().await;
        if let Some(state) = states.get(&uuid) {
            // Clean up old restart timestamps (older than 5 seconds)
            let now = Instant::now();
            let recent_count = state.recent_restarts
                .iter()
                .filter(|&&t| now.duration_since(t) < Duration::from_secs(5))
                .count();
            
            // Default: max 10 restarts within 5 seconds window
            let max_rapid_restarts = options.max_restarts.min(10);
            if recent_count >= max_rapid_restarts as usize {
                warn!("⚠️ App {} restarting too rapidly ({} restarts in 5s), cooling down", uuid, recent_count);
                return false;
            }
        }
        
        true
    }
    
    /// Calculate restart delay with exponential backoff
    pub async fn get_restart_delay(&self, uuid: Uuid, options: &AppOptions) -> Duration {
        let mut states = self.states.write().await;
        let state = states.entry(uuid).or_insert(RestartState {
            restart_count: 0,
            last_restart: Instant::now(),
            last_backoff_ms: options.restart_delay_ms,
            consecutive_failures: 0,
            recent_restarts: Vec::new(),
        });
        
        let delay_ms = if options.exponential_backoff {
            // Exponential backoff: delay * 2^failures
            let backoff = state.last_backoff_ms * 2u64.pow(state.consecutive_failures.min(10));
            let capped = backoff.min(options.max_backoff_ms);
            state.last_backoff_ms = capped;
            capped
        } else {
            options.restart_delay_ms
        };
        
        Duration::from_millis(delay_ms)
    }
    
    /// Record a restart attempt
    pub async fn record_restart(&self, uuid: Uuid) {
        let mut states = self.states.write().await;
        let now = Instant::now();
        
        let state = states.entry(uuid).or_insert(RestartState {
            restart_count: 0,
            last_restart: now,
            last_backoff_ms: 1000,
            consecutive_failures: 0,
            recent_restarts: Vec::new(),
        });
        
        state.restart_count += 1;
        state.last_restart = now;
        state.consecutive_failures += 1;
        
        // Add to recent restarts and clean up old ones (older than 5 seconds)
        state.recent_restarts.push(now);
        state.recent_restarts.retain(|&t| now.duration_since(t) < Duration::from_secs(5));
        
        info!("🔄 Recorded restart #{} for app {} (recent: {} in 5s)", 
              state.restart_count, uuid, state.recent_restarts.len());
    }
    
    /// Record successful run (resets consecutive failures)
    pub async fn record_success(&self, uuid: Uuid) {
        let mut states = self.states.write().await;
        if let Some(state) = states.get_mut(&uuid) {
            state.consecutive_failures = 0;
            state.last_backoff_ms = 1000; // Reset backoff
            
            // Clean up old restart timestamps
            let now = Instant::now();
            state.recent_restarts.retain(|&t| now.duration_since(t) < Duration::from_secs(5));
            
            info!("✅ Reset failure count for app {} (recent restarts: {} in 5s)", 
                  uuid, state.recent_restarts.len());
        }
    }
    
    /// Clear restart state for an app
    pub async fn clear_state(&self, uuid: Uuid) {
        let mut states = self.states.write().await;
        states.remove(&uuid);
    }
    
    /// Get restart info for an app
    pub async fn get_restart_info(&self, uuid: Uuid) -> (u32, Option<Instant>) {
        let states = self.states.read().await;
        if let Some(state) = states.get(&uuid) {
            (state.restart_count, Some(state.last_restart))
        } else {
            (0, None)
        }
    }
    
    /// Handle app completion and trigger restart if needed
    pub async fn handle_app_completion(
        &self,
        uuid: Uuid,
        stop_reason: StopReason,
        repository: Arc<crate::repository::Repository>,
        runner: Arc<crate::runner::WasmRunner>,
        rungroups: Arc<crate::rungroups::RunGroupManager>,
    ) {
        // Get app info
        let app_info = match repository.get_app(uuid).await {
            Ok(info) => info,
            Err(e) => {
                error!("Failed to get app info for restart: {}", e);
                return;
            }
        };
        
        // Check if we should restart
        if !self.should_restart(uuid, &app_info.metadata.options, &stop_reason).await {
            info!("🛑 App {} stopped, not restarting (policy: {:?})", uuid, app_info.metadata.options.restart_policy);
            self.clear_state(uuid).await;
            return;
        }
        
        // Calculate restart delay
        let delay = self.get_restart_delay(uuid, &app_info.metadata.options).await;
        info!("⏱️ Restarting app {} in {:?}", uuid, delay);
        
        // Record the restart
        self.record_restart(uuid).await;
        
        // Update restart info in repository
        let (restart_count, _) = self.get_restart_info(uuid).await;
        repository.update_restart_info(uuid, restart_count).await;
        
        // Wait for delay
        sleep(delay).await;
        
        // Restart the app!
        info!("🔄 Restarting app {} (attempt #{})", uuid, restart_count);
        
        // IMPORTANT: Stop the app first to clean up process_manager state
        // The app has already completed, but we need to clean up its registration
        let _ = runner.stop_app(uuid).await;
        info!("🧹 Cleaned up process state for app {} before restart", uuid);
        
        // Get TTY channel if available for this app
        let tty_tx = {
            let ttys = self.tty_txs.read().await;
            ttys.get(&uuid).cloned()
        };
        
        // For auto-restart apps, use the registered completion channel
        // This ensures continuous restarts as the WebSocket session will handle it
        let completion_tx = if app_info.metadata.options.auto_restart {
            let txs = self.completion_txs.read().await;
            txs.get(&uuid).cloned()
        } else {
            None
        };
        
        // Start app with appropriate completion handler
        match runner.start_app(
            uuid,
            repository.clone(),
            rungroups.clone(),
            completion_tx,  // Will be Some for auto-restart apps
            tty_tx,  // Include TTY support for auto-restarted apps!
        ).await {
            Ok(pid) => {
                info!("✅ App {} restarted with PID {}", uuid, pid);
                
                // Update repository status
                let status_result = repository.update_status(
                    uuid,
                    AppStatus::Running {
                        pid,
                        started_at: Utc::now(),
                    },
                );
                info!("📊 Updated repository status for {}: {:?}", uuid, status_result);
                
                // Register with rungroups
                rungroups.register_running(uuid, &app_info.metadata.run_group).await;
                info!("📋 Registered app {} with rungroup {}", uuid, app_info.metadata.run_group);
                
                // Notify all WebSocket clients about the restart
                let sessions_count = self.ws_tx.read().await.len();
                info!("📡 Broadcasting AppStarted to {} WebSocket sessions", sessions_count);
                self.broadcast_message(ServerMessage::AppStarted { uuid, pid }).await;
                info!("📡 Notified WebSocket clients about app {} restart", uuid);
                
                // If it runs for > 10 seconds, consider it successful
                let states = self.states.clone();
                tokio::spawn(async move {
                    sleep(Duration::from_secs(10)).await;
                    // Reset failure count if app runs successfully
                    let mut states = states.write().await;
                    if let Some(state) = states.get_mut(&uuid) {
                        state.consecutive_failures = 0;
                        state.last_backoff_ms = 1000;
                        info!("✅ Reset failure count for app {} after successful run", uuid);
                    }
                });
            }
            Err(e) => {
                error!("❌ Failed to restart app {}: {}", uuid, e);
                
                // Notify WebSocket clients about the failure
                self.broadcast_message(ServerMessage::AppStopped { 
                    uuid, 
                    reason: StopReason::Crashed(format!("Failed to restart: {}", e)) 
                }).await;
            }
        }
    }
}