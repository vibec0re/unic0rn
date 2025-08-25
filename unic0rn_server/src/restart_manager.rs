//! Handles app crash detection and automatic restart with exponential backoff

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tokio::time::sleep;
use uuid::Uuid;
use tracing::{info, warn, error};

use unic0rn_data::{AppOptions, RestartPolicy, StopReason};

#[derive(Debug, Clone)]
struct RestartState {
    restart_count: u32,
    last_restart: Instant,
    last_backoff_ms: u64,
    consecutive_failures: u32,
}

pub struct RestartManager {
    states: Arc<RwLock<HashMap<Uuid, RestartState>>>,
}

impl RestartManager {
    pub fn new() -> Self {
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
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
        
        // Check if we've hit max restarts
        let states = self.states.read().await;
        if let Some(state) = states.get(&uuid) {
            if state.restart_count >= options.max_restarts {
                warn!("⚠️ App {} hit max restarts ({}), not restarting", uuid, options.max_restarts);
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
        let state = states.entry(uuid).or_insert(RestartState {
            restart_count: 0,
            last_restart: Instant::now(),
            last_backoff_ms: 1000,
            consecutive_failures: 0,
        });
        
        state.restart_count += 1;
        state.last_restart = Instant::now();
        state.consecutive_failures += 1;
        
        info!("🔄 Recorded restart #{} for app {}", state.restart_count, uuid);
    }
    
    /// Record successful run (resets consecutive failures)
    pub async fn record_success(&self, uuid: Uuid) {
        let mut states = self.states.write().await;
        if let Some(state) = states.get_mut(&uuid) {
            state.consecutive_failures = 0;
            state.last_backoff_ms = 1000; // Reset backoff
            info!("✅ Reset failure count for app {}", uuid);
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
        
        // Start app without completion handler to avoid infinite loop
        match runner.start_app(
            uuid,
            repository.clone(),
            rungroups.clone(),
            None,  // No completion handler for auto-restart
            None,  // No TTY for auto-restart
        ).await {
            Ok(pid) => {
                info!("✅ App {} restarted with PID {}", uuid, pid);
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
            }
        }
    }
}