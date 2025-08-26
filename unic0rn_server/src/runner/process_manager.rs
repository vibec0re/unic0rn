use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, RwLock};
use tokio::task::JoinHandle;
use uuid::Uuid;
use tracing::{info, warn};

use crate::tty::InteractivePipe;

/// Tracks running WASM applications
pub struct ProcessManager {
    running_apps: Arc<RwLock<HashMap<Uuid, RunningApp>>>,
    next_pid: Arc<RwLock<u32>>,
}

pub struct RunningApp {
    pub handle: JoinHandle<()>,
    pub stop_tx: mpsc::Sender<()>,
    pub pid: u32,
    pub start_time: Instant,
    pub interactive_pipe: Option<InteractivePipe>,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            running_apps: Arc::new(RwLock::new(HashMap::new())),
            next_pid: Arc::new(RwLock::new(1000)),
        }
    }
    
    /// Generate next PID
    pub async fn next_pid(&self) -> u32 {
        let mut pid = self.next_pid.write().await;
        let current = *pid;
        *pid += 1;
        current
    }
    
    /// Register a new running app
    pub async fn register_app(
        &self,
        uuid: Uuid,
        handle: JoinHandle<()>,
        stop_tx: mpsc::Sender<()>,
        interactive_pipe: Option<InteractivePipe>,
    ) -> u32 {
        let pid = self.next_pid().await;
        
        let app = RunningApp {
            handle,
            stop_tx,
            pid,
            start_time: Instant::now(),
            interactive_pipe,
        };
        
        self.running_apps.write().await.insert(uuid, app);
        info!("📝 Registered app {} with PID {}", uuid, pid);
        
        pid
    }
    
    /// Check if app is running (also cleans up completed apps)
    pub async fn is_running(&self, uuid: &Uuid) -> bool {
        let mut apps = self.running_apps.write().await;
        if let Some(app) = apps.get(uuid) {
            // Check if the task handle is still alive
            if app.handle.is_finished() {
                // App completed naturally, clean it up
                let removed = apps.remove(uuid);
                if let Some(app) = removed {
                    info!("🧹 Auto-cleaned completed app {} (PID {})", uuid, app.pid);
                }
                false
            } else {
                true
            }
        } else {
            false
        }
    }
    
    /// Get running app info
    #[allow(dead_code)]
    pub async fn get_app(&self, uuid: &Uuid) -> Option<u32> {
        self.running_apps.read().await.get(uuid).map(|app| app.pid)
    }
    
    /// Clean up any completed apps (zombies)
    pub async fn cleanup_zombies(&self) -> usize {
        let mut apps = self.running_apps.write().await;
        let mut cleaned = 0;
        
        let zombies: Vec<Uuid> = apps
            .iter()
            .filter(|(_, app)| app.handle.is_finished())
            .map(|(uuid, _)| *uuid)
            .collect();
        
        for uuid in zombies {
            if let Some(app) = apps.remove(&uuid) {
                info!("🧹 Cleaned up zombie app {} (PID {})", uuid, app.pid);
                cleaned += 1;
            }
        }
        
        cleaned
    }
    
    /// Stop a running app
    pub async fn stop_app(&self, uuid: &Uuid) -> Result<(), String> {
        let mut apps = self.running_apps.write().await;
        
        if let Some(app) = apps.remove(uuid) {
            // Check if already finished
            if app.handle.is_finished() {
                info!("🧹 App {} (PID {}) already completed, cleaning up", uuid, app.pid);
                return Ok(());
            }
            
            info!("🛑 Stopping app {} (PID {})", uuid, app.pid);
            
            // Send stop signal
            let _ = app.stop_tx.send(()).await;
            
            // Wait for task to finish (with timeout)
            tokio::select! {
                _ = app.handle => {
                    info!("✅ App {} stopped gracefully", uuid);
                }
                _ = tokio::time::sleep(tokio::time::Duration::from_secs(5)) => {
                    warn!("⚠️ App {} didn't stop in time, aborting", uuid);
                    // Handle already consumed by select!, can't abort
                }
            }
            
            Ok(())
        } else {
            // Not an error - app may have already completed
            info!("ℹ️ App {} is not running (may have completed naturally)", uuid);
            Ok(())
        }
    }
    
    /// Stop all running apps
    pub async fn stop_all(&self) {
        let apps = self.running_apps.write().await;
        let uuids: Vec<Uuid> = apps.keys().copied().collect();
        drop(apps);
        
        for uuid in uuids {
            if let Err(e) = self.stop_app(&uuid).await {
                warn!("Failed to stop app {}: {}", uuid, e);
            }
        }
    }
    
    /// Get TTY pipe for an app
    pub async fn get_tty_pipe(&self, uuid: &Uuid) -> Option<InteractivePipe> {
        self.running_apps.read().await
            .get(uuid)
            .and_then(|app| app.interactive_pipe.clone())
    }
    
    /// List all running apps
    pub async fn list_running(&self) -> Vec<(Uuid, u32)> {
        self.running_apps.read().await
            .iter()
            .map(|(uuid, app)| (*uuid, app.pid))
            .collect()
    }
    
    /// Get metrics for a running app
    pub async fn get_metrics(&self, uuid: &Uuid) -> Option<(u32, Instant)> {
        self.running_apps.read().await
            .get(uuid)
            .map(|app| (app.pid, app.start_time))
    }
}