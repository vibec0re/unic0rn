// Runner module - orchestrates WASM execution in sandboxed environments
pub mod sandbox;
pub mod process_manager;
pub mod runtime_manager;
pub mod manifest_extractor;

use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use uuid::Uuid;
use wasmtime::Engine;

pub use process_manager::{ProcessManager, RunningApp};
pub use runtime_manager::RuntimeManager;
pub use manifest_extractor::ManifestExtractor;

/// Main runner that coordinates all WASM execution
pub struct WasmRunner {
    engine: Arc<Engine>,
    process_manager: Arc<ProcessManager>,
    runtime_manager: Arc<RuntimeManager>,
    manifest_extractor: Arc<ManifestExtractor>,
    config: crate::config::Config,
}

impl WasmRunner {
    pub fn new(config: &crate::config::Config) -> Self {
        let engine = Arc::new(create_engine(config));
        let runtime_manager = Arc::new(RuntimeManager::new(
            &config.runner.runtimes,
            engine.clone()
        ));
        
        Self {
            engine: engine.clone(),
            process_manager: Arc::new(ProcessManager::new()),
            runtime_manager,
            manifest_extractor: Arc::new(ManifestExtractor::new(engine.clone())),
            config: config.clone(),
        }
    }
    
    // Delegate to old runner for now - will be migrated
    pub async fn start_app(
        &self,
        _uuid: uuid::Uuid,
        _repository: Arc<crate::repository::Repository>,
        _rungroups: Arc<crate::rungroups::RunGroupManager>,
        _completion_tx: Option<tokio::sync::mpsc::UnboundedSender<uuid::Uuid>>,
        _tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(uuid::Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        // TODO: Implement using new structure
        Err(unic0rn_data::AppError::Internal("Not yet implemented".to_string()))
    }
    
    pub async fn stop_app(&self, uuid: uuid::Uuid) -> Result<(), unic0rn_data::AppError> {
        self.process_manager.stop_app(&uuid).await
            .map_err(|e| unic0rn_data::AppError::Internal(e))
    }
    
    pub async fn restart_app(
        &self,
        uuid: uuid::Uuid,
        repository: Arc<crate::repository::Repository>,
        rungroups: Arc<crate::rungroups::RunGroupManager>,
        completion_tx: Option<tokio::sync::mpsc::UnboundedSender<uuid::Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(uuid::Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        self.stop_app(uuid).await.ok(); // Ignore if not running
        self.start_app(uuid, repository, rungroups, completion_tx, tty_output_tx).await
    }
    
    pub async fn get_metrics(&self, uuid: uuid::Uuid) -> Option<unic0rn_data::ResourceStats> {
        // TODO: Implement real metrics
        if let Some((pid, start_time)) = self.process_manager.get_metrics(&uuid).await {
            let elapsed = start_time.elapsed();
            Some(unic0rn_data::ResourceStats {
                memory_bytes: 0,  // TODO: Real memory
                memory_limit: 104857600, // 100MB default
                fuel_consumed: None,
                fuel_remaining: None,
                cpu_time_ms: 0,   // TODO: Real CPU time
                wall_time_ms: elapsed.as_millis() as u64,
                instances: 1,
                tables: 0,
                memories: 1,
                timestamp: chrono::Utc::now(),
            })
        } else {
            None
        }
    }
    
    pub async fn has_tty(&self, uuid: uuid::Uuid) -> bool {
        self.process_manager.get_tty_pipe(&uuid).await.is_some()
    }
    
    pub async fn send_tty_input(&self, uuid: uuid::Uuid, data: &[u8]) -> Result<(), unic0rn_data::AppError> {
        if let Some(mut pipe) = self.process_manager.get_tty_pipe(&uuid).await {
            use std::io::Write;
            pipe.write_all(data)
                .map_err(|e| unic0rn_data::AppError::Internal(format!("TTY write failed: {}", e)))?;
            Ok(())
        } else {
            Err(unic0rn_data::AppError::NotFound(uuid))
        }
    }
    
    pub async fn update_tty_output(
        &self,
        _uuid: uuid::Uuid,
        _tx: tokio::sync::mpsc::UnboundedSender<(uuid::Uuid, Vec<u8>)>,
    ) -> Result<(), unic0rn_data::AppError> {
        // TODO: Implement TTY output update
        Ok(())
    }
    
    pub async fn extract_manifest(&self, wasm: &[u8]) -> Result<unic0rn_data::AppManifest, String> {
        self.manifest_extractor.extract_from_wasm(wasm).await
    }
    
    pub async fn extract_python_manifest(&self, script: &[u8]) -> Result<unic0rn_data::AppManifest, String> {
        let python_module = self.runtime_manager.get_module("python");
        self.manifest_extractor.extract_from_python(script, python_module).await
    }
    
    pub async fn start_python_app(
        &self,
        _uuid: uuid::Uuid,
        _repository: Arc<crate::repository::Repository>,
        _rungroups: Arc<crate::rungroups::RunGroupManager>,
        _completion_tx: Option<tokio::sync::mpsc::UnboundedSender<uuid::Uuid>>,
        _tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(uuid::Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        // TODO: Implement Python app startup
        Err(unic0rn_data::AppError::Internal("Python startup not yet implemented".to_string()))
    }
}

/// Create Wasmtime engine with config
fn create_engine(config: &crate::config::Config) -> Engine {
    let mut engine_config = wasmtime::Config::new();
    
    // Use configured optimization level
    let opt_level = match config.runner.cranelift_optimization.as_str() {
        "Speed" => wasmtime::OptLevel::Speed,
        "SpeedAndSize" => wasmtime::OptLevel::SpeedAndSize,
        "None" => wasmtime::OptLevel::None,
        _ => wasmtime::OptLevel::Speed,
    };
    
    engine_config.cranelift_opt_level(opt_level);
    engine_config.strategy(wasmtime::Strategy::Cranelift);
    
    // Enable module caching based on config
    if config.runner.enable_caching {
        engine_config.cache_config_load_default().ok();
    }
    
    engine_config.wasm_memory64(false);
    engine_config.wasm_threads(false);
    engine_config.wasm_reference_types(true);
    engine_config.async_support(true);
    
    Engine::new(&engine_config).expect("Failed to create WASM engine")
}