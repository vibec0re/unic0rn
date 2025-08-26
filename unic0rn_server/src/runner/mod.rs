// Runner module - orchestrates WASM execution in sandboxed environments
pub mod sandbox;
pub mod process_manager;
pub mod runtime_manager;
pub mod manifest_extractor;

use std::sync::Arc;
use std::path::Path;
use wasmtime::Engine;

pub use process_manager::ProcessManager;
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
        let runtime_dir = Path::new(&config.runner.runtimes);
        let runtime_manager = Arc::new(RuntimeManager::with_engine(
            runtime_dir,
            engine.clone()
        ));
        let manifest_extractor = Arc::new(ManifestExtractor::new(runtime_manager.clone()));
        
        Self {
            engine: engine.clone(),
            process_manager: Arc::new(ProcessManager::new()),
            runtime_manager,
            manifest_extractor,
            config: config.clone(),
        }
    }
    
    // Delegate to sandbox executors
    pub async fn start_app(
        &self,
        uuid: uuid::Uuid,
        repository: Arc<crate::repository::Repository>,
        rungroups: Arc<crate::rungroups::RunGroupManager>,
        completion_tx: Option<tokio::sync::mpsc::Sender<uuid::Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(uuid::Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        // Check if already running
        if self.process_manager.is_running(&uuid).await {
            return Err(unic0rn_data::AppError::AlreadyRunning(uuid));
        }
        
        // Get app info
        let app_info = repository.get_app(uuid).await?;
        
        // Check RunGroup constraints
        if let Some(killed_uuid) = rungroups.get_app_to_kill(&app_info.metadata.run_group).await {
            // Need to stop the other app first
            if let Err(e) = self.stop_app(killed_uuid).await {
                tracing::warn!("Failed to stop app {} for rungroup: {}", killed_uuid, e);
            }
        }
        
        // Get storage directory
        let storage_dir = repository.storage_dir(uuid);
        
        // Create sandbox executor based on runtime type
        let pid = match app_info.metadata.runtime_type {
            unic0rn_data::RuntimeType::PythonScript => {
                // Use runtime executor for Python
                let executor = sandbox::WasiRuntimeExecutor::new(
                    self.engine.clone(),
                    self.config.clone(),
                    self.process_manager.clone(),
                );
                executor.execute_python(
                    uuid,
                    &app_info.metadata,
                    storage_dir,
                    repository.clone(),
                    completion_tx,
                    tty_output_tx,
                ).await?
            }
            _ => {
                // Use native executor for WASM
                let wasm = repository.get_wasm(uuid).await?;
                let executor = sandbox::WasiNativeExecutor::new(
                    self.engine.clone(),
                    self.config.clone(),
                    self.process_manager.clone(),
                );
                executor.execute(
                    uuid,
                    &wasm,
                    storage_dir,
                    repository.clone(),
                    completion_tx,
                    tty_output_tx,
                ).await?
            }
        };
        
        // Process tracking is handled inside the sandbox executors
        // which call self.process_manager.register_app()
        
        // Mark as started in RunGroup
        rungroups.register_running(uuid, &app_info.metadata.run_group).await;
        
        Ok(pid)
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
        completion_tx: Option<tokio::sync::mpsc::Sender<uuid::Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(uuid::Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        self.stop_app(uuid).await.ok(); // Ignore if not running
        self.start_app(uuid, repository, rungroups, completion_tx, tty_output_tx).await
    }
    
    pub async fn get_metrics(&self, uuid: uuid::Uuid) -> Option<unic0rn_data::ResourceStats> {
        if let Some((pid, start_time)) = self.process_manager.get_metrics(&uuid).await {
            let elapsed = start_time.elapsed();
            
            // Get real memory usage from /proc/{pid}/status
            let memory_bytes = self.get_process_memory(pid).await.unwrap_or(0);
            
            // Get CPU time from /proc/{pid}/stat
            let cpu_time_ms = self.get_process_cpu_time(pid).await.unwrap_or(0);
            
            Some(unic0rn_data::ResourceStats {
                memory_bytes,
                memory_limit: 104857600, // 100MB default
                fuel_consumed: None,
                fuel_remaining: None,
                cpu_time_ms,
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
    
    async fn get_process_memory(&self, pid: u32) -> Option<u64> {
        // Read VmRSS from /proc/{pid}/status
        let status_path = format!("/proc/{}/status", pid);
        match tokio::fs::read_to_string(&status_path).await {
            Ok(content) => {
                for line in content.lines() {
                    if line.starts_with("VmRSS:") {
                        let parts: Vec<&str> = line.split_whitespace().collect();
                        if parts.len() >= 2 {
                            if let Ok(kb) = parts[1].parse::<u64>() {
                                return Some(kb * 1024); // Convert KB to bytes
                            }
                        }
                    }
                }
                None
            }
            Err(_) => None,
        }
    }
    
    async fn get_process_cpu_time(&self, pid: u32) -> Option<u64> {
        // Read CPU time from /proc/{pid}/stat
        let stat_path = format!("/proc/{}/stat", pid);
        match tokio::fs::read_to_string(&stat_path).await {
            Ok(content) => {
                // Format: pid (name) state ... utime stime ...
                // Fields 14 (utime) and 15 (stime) are what we want
                let fields: Vec<&str> = content.split_whitespace().collect();
                if fields.len() > 15 {
                    let utime = fields[13].parse::<u64>().unwrap_or(0);
                    let stime = fields[14].parse::<u64>().unwrap_or(0);
                    // Convert clock ticks to milliseconds (assumes 100 Hz)
                    Some((utime + stime) * 10)
                }  else {
                    None
                }
            }
            Err(_) => None,
        }
    }
    
    pub async fn has_tty(&self, uuid: uuid::Uuid) -> bool {
        self.process_manager.get_tty_pipe(&uuid).await.is_some()
    }
    
    pub async fn send_tty_input(&self, uuid: uuid::Uuid, data: &[u8]) -> Result<(), unic0rn_data::AppError> {
        if let Some(pipe) = self.process_manager.get_tty_pipe(&uuid).await {
            // Use send_input to send data TO the WASI app (not write_all which sends OUTPUT)
            pipe.send_input(data)
                .map_err(|e| unic0rn_data::AppError::Internal(format!("TTY input failed: {}", e)))?;
            Ok(())
        } else {
            Err(unic0rn_data::AppError::NotFound(uuid))
        }
    }
    
    pub async fn update_tty_output(
        &self,
        uuid: uuid::Uuid,
        tx: tokio::sync::mpsc::UnboundedSender<(uuid::Uuid, Vec<u8>)>,
    ) -> Result<(), unic0rn_data::AppError> {
        if let Some(pipe) = self.process_manager.get_tty_pipe(&uuid).await {
            pipe.update_output_sender(tx);
            Ok(())
        } else {
            Err(unic0rn_data::AppError::NotFound(uuid))
        }
    }
    
    pub async fn extract_manifest(&self, wasm: &[u8]) -> Result<unic0rn_data::AppManifest, String> {
        self.manifest_extractor.extract_from_wasm(wasm).await
    }
    
    pub async fn extract_python_manifest(&self, script: &[u8]) -> Result<(unic0rn_data::AppManifest, bool), String> {
        self.manifest_extractor.extract_from_python(script).await
    }
    
    pub async fn start_python_app(
        &self,
        uuid: uuid::Uuid,
        repository: Arc<crate::repository::Repository>,
        rungroups: Arc<crate::rungroups::RunGroupManager>,
        completion_tx: Option<tokio::sync::mpsc::Sender<uuid::Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(uuid::Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        // Just delegate to start_app - it handles Python apps
        self.start_app(uuid, repository, rungroups, completion_tx, tty_output_tx).await
    }
}

/// Create Wasmtime engine with config
pub fn create_engine(config: &crate::config::Config) -> Engine {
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