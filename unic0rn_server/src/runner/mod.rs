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
    
    // Delegate methods will be added as we refactor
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