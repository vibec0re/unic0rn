//! Direct execution of WASM components/modules in sandbox
//! This temporarily delegates to the old runner during migration

use std::sync::Arc;
use uuid::Uuid;
use tracing::info;

pub struct WasiNativeExecutor {
    engine: Arc<wasmtime::Engine>,
    config: crate::config::Config,
}

impl WasiNativeExecutor {
    pub fn new(engine: Arc<wasmtime::Engine>, config: crate::config::Config) -> Self {
        Self { engine, config }
    }
    
    /// Execute a native WASM component/module directly
    /// TODO: Migrate sandbox execution logic from runner_old.rs
    pub async fn execute(
        &self,
        uuid: Uuid,
        wasm_bytes: &[u8],
        storage_dir: std::path::PathBuf,
        repository: Arc<crate::repository::Repository>,
        completion_tx: Option<tokio::sync::mpsc::UnboundedSender<Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        info!("⚡ Executing native WASM for app {} (delegating to old runner)", uuid);
        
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
        
        old_runner.start_app(
            uuid,
            wasm_bytes.to_vec(),
            storage_dir,
            repository,
            completion_tx_old,
            tty_output_tx,
        ).await
    }
}