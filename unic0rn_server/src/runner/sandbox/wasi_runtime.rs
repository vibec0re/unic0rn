//! Execute scripts through language runtimes (all on WASI!)
//! This temporarily delegates to the old runner during migration

use std::sync::Arc;
use uuid::Uuid;
use tracing::info;

pub struct WasiRuntimeExecutor {
    engine: Arc<wasmtime::Engine>,
    config: crate::config::Config,
}

impl WasiRuntimeExecutor {
    pub fn new(engine: Arc<wasmtime::Engine>, config: crate::config::Config) -> Self {
        Self { engine, config }
    }
    
    /// Execute a Python script through the Python runtime (in WASI sandbox)
    /// TODO: Migrate Python execution logic from runner_old.rs
    pub async fn execute_python(
        &self,
        uuid: Uuid,
        metadata: &unic0rn_data::AppMetadata,
        storage_dir: std::path::PathBuf,
        repository: Arc<crate::repository::Repository>,
        completion_tx: Option<tokio::sync::mpsc::UnboundedSender<Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        info!("🐍 Executing Python script for app {} (delegating to old runner)", uuid);
        
        // For now, delegate to the old runner
        // This will be replaced with proper sandbox execution
        let old_runner = crate::runner_old::WasmRunner::new(&self.config);
        
        // Convert to old runner's expected types
        let completion_tx_old = completion_tx.map(|tx| {
            let (tx_old, mut rx) = tokio::sync::mpsc::channel(1);
            tokio::spawn(async move {
                while let Some(uuid) = rx.recv().await {
                    let _ = tx.send(uuid);
                }
            });
            tx_old
        });
        
        // Get script name from metadata
        let script_name = metadata.script_name.as_ref()
            .ok_or_else(|| unic0rn_data::AppError::Internal("Python app missing script name".to_string()))?
            .clone();
        
        old_runner.start_python_app(
            uuid,
            script_name,
            storage_dir,
            repository.clone(),
            completion_tx_old,
            tty_output_tx,
        ).await
    }
}