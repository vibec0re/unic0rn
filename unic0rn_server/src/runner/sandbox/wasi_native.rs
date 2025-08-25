//! Direct execution of WASM components/modules in sandbox
//! This temporarily delegates to the old runner during migration

use std::sync::Arc;
use uuid::Uuid;
use tracing::info;

pub struct WasiNativeExecutor {
    engine: Arc<wasmtime::Engine>,
    config: crate::config::Config,
    process_manager: Arc<crate::runner::ProcessManager>,
}

impl WasiNativeExecutor {
    pub fn new(
        engine: Arc<wasmtime::Engine>,
        config: crate::config::Config,
        process_manager: Arc<crate::runner::ProcessManager>,
    ) -> Self {
        Self { engine, config, process_manager }
    }
    
    /// Execute a native WASM component/module directly
    /// TODO: Migrate sandbox execution logic from runner_old.rs
    pub async fn execute(
        &self,
        uuid: Uuid,
        wasm_bytes: &[u8],
        storage_dir: std::path::PathBuf,
        repository: Arc<crate::repository::Repository>,
        completion_tx: Option<tokio::sync::mpsc::Sender<Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        info!("⚡ Executing native WASM for app {} (delegating to old runner)", uuid);
        
        // For now, delegate to the old runner with the new process manager
        // This will be replaced with proper sandbox execution
        let old_runner = crate::runner_old::WasmRunner::with_process_manager(
            &self.config,
            self.process_manager.clone()
        );
        
        // Old runner expects the same type now
        let completion_tx_old = completion_tx;
        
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