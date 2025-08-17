use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::{mpsc, RwLock};
use tokio::task::JoinHandle;
use uuid::Uuid;
use wasmtime::{Engine, Module, Store, Linker};
use wasmtime::Config;
use wasmtime_wasi::preview1::{self, WasiP1Ctx};
use wasmtime_wasi::WasiCtxBuilder;
use tracing::{info, error};
use unic0rn_data::{OutputType, AppError};

pub struct WasmRunner {
    engine: Engine,
    running_apps: Arc<RwLock<HashMap<Uuid, RunningApp>>>,
}

struct RunningApp {
    handle: JoinHandle<()>,
    stop_tx: mpsc::Sender<()>,
    pid: u32,
}

impl WasmRunner {
    pub fn new() -> Self {
        let mut config = Config::new();
        config.wasm_memory64(false);
        config.wasm_threads(false);
        config.wasm_reference_types(true);
        config.async_support(true);  // Enable async support for WASI
        
        let engine = Engine::new(&config).expect("Failed to create WASM engine");
        
        Self {
            engine,
            running_apps: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn start_app(
        &self,
        uuid: Uuid,
        wasm_bytes: Vec<u8>,
        output_tx: mpsc::Sender<(OutputType, Vec<u8>)>,
        completion_tx: Option<mpsc::Sender<Uuid>>,
    ) -> Result<u32, AppError> {
        let running = self.running_apps.read().await;
        if running.contains_key(&uuid) {
            return Err(AppError::AlreadyRunning(uuid));
        }
        drop(running);

        let module = Module::new(&self.engine, &wasm_bytes)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;

        let (stop_tx, mut stop_rx) = mpsc::channel(1);
        let pid = std::process::id();
        
        let engine = self.engine.clone();
        let running_apps = self.running_apps.clone();
        let completion_tx = completion_tx.clone();
        
        let handle = tokio::spawn(async move {
            let result = Self::run_wasm_app(
                engine,
                module,
                output_tx.clone(),
                &mut stop_rx,
            ).await;

            match result {
                Ok(()) => {
                    info!("App {} completed successfully", uuid);
                }
                Err(e) => {
                    error!("App {} crashed: {}", uuid, e);
                    let _ = output_tx.send((
                        OutputType::Stderr,
                        format!("App crashed: {}\n", e).into_bytes()
                    )).await;
                }
            }

            let mut running = running_apps.write().await;
            running.remove(&uuid);
            
            // Notify completion
            if let Some(tx) = completion_tx {
                let _ = tx.send(uuid).await;
            }
        });

        let mut running = self.running_apps.write().await;
        running.insert(uuid, RunningApp {
            handle,
            stop_tx,
            pid,
        });

        Ok(pid)
    }

    async fn run_wasm_app(
        engine: Engine,
        module: Module,
        output_tx: mpsc::Sender<(OutputType, Vec<u8>)>,
        stop_rx: &mut mpsc::Receiver<()>,
    ) -> anyhow::Result<()> {
        // Check if this is a WASI module by looking for WASI imports
        let is_wasi = module.imports().any(|import| import.module() == "wasi_snapshot_preview1");
        
        if is_wasi {
            info!("🚀 Running WASI app with full std support!");
            Self::run_wasi_app(engine, module, output_tx, stop_rx).await
        } else {
            info!("Running standard WASM app");
            Self::run_standard_app(engine, module, output_tx, stop_rx).await
        }
    }
    
    async fn run_wasi_app(
        engine: Engine,
        module: Module,
        output_tx: mpsc::Sender<(OutputType, Vec<u8>)>,
        stop_rx: &mut mpsc::Receiver<()>,
    ) -> anyhow::Result<()> {
        info!("Running WASI module with full WASI Preview 1 support");
        
        // Send a notification
        let _ = output_tx.send((
            OutputType::Stdout, 
            b"[WASI] Running WASI module with full stdio and filesystem support\n".to_vec()
        )).await;
        
        // Create pipes for capturing stdout/stderr
        let stdout = wasmtime_wasi::pipe::MemoryOutputPipe::new(4096);
        let stderr = wasmtime_wasi::pipe::MemoryOutputPipe::new(4096);
        
        // Create WASI context with pipes for stdio
        let wasi_ctx = WasiCtxBuilder::new()
            .stdout(stdout.clone())
            .stderr(stderr.clone())
            .inherit_env()
            .inherit_args()
            .build_p1();

        // Create linker and add WASI Preview 1 imports
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&engine);
        preview1::add_to_linker_async(&mut linker, |t| t)?;

        // Add custom display_send function for compatibility
        linker.func_wrap_async("env", "display_send", {
            let output_tx = output_tx.clone();
            move |mut caller: wasmtime::Caller<'_, WasiP1Ctx>, (ptr, len): (i32, i32)| {
                let output_tx = output_tx.clone();
                Box::new(async move {
                    let memory = caller.get_export("memory")
                        .and_then(|e| e.into_memory())
                        .ok_or_else(|| anyhow::anyhow!("Failed to get memory"))?;
                    
                    let data = memory.data(&caller);
                    let start = ptr as usize;
                    let end = start + len as usize;
                    
                    if end <= data.len() {
                        let message = data[start..end].to_vec();
                        // Log what we're sending
                        if let Ok(text) = std::str::from_utf8(&message) {
                            info!("WASM output: {}", text.trim());
                        }
                        let _ = output_tx.send((OutputType::Stdout, message)).await;
                    }
                    
                    Ok(())
                })
            }
        })?;

        // Create store with WASI context
        let mut store = Store::new(&engine, wasi_ctx);
        
        // Instantiate the module
        let instance = linker.instantiate_async(&mut store, &module).await?;
        
        // Try to get and call the _start function (WASI entry point)
        match instance.get_typed_func::<(), ()>(&mut store, "_start") {
            Ok(start_func) => {
                info!("Starting WASI app with _start function");
                
                tokio::select! {
                    result = start_func.call_async(&mut store, ()) => {
                        result?;
                        info!("WASI app _start function completed");
                    }
                    _ = stop_rx.recv() => {
                        info!("WASI app stop requested");
                    }
                }
            }
            Err(_) => {
                // Fallback to main function if _start is not available
                // Try with i32 return type first (common for main)
                match instance.get_typed_func::<(), i32>(&mut store, "main") {
                    Ok(main_func) => {
                        info!("Starting WASI app with main function (returns i32)");
                        
                        tokio::select! {
                            result = main_func.call_async(&mut store, ()) => {
                                let exit_code = result?;
                                info!("WASI app main function completed with exit code: {}", exit_code);
                            }
                            _ = stop_rx.recv() => {
                                info!("WASI app stop requested");
                            }
                        }
                    }
                    Err(_) => {
                        // Try with void return type
                        match instance.get_typed_func::<(), ()>(&mut store, "main") {
                            Ok(main_func) => {
                                info!("Starting WASI app with main function (returns void)");
                                
                                tokio::select! {
                                    result = main_func.call_async(&mut store, ()) => {
                                        result?;
                                        info!("WASI app main function completed");
                                    }
                                    _ = stop_rx.recv() => {
                                        info!("WASI app stop requested");
                                    }
                                }
                            }
                            Err(e) => {
                                return Err(anyhow::anyhow!("No _start or main function found in WASI module: {}", e));
                            }
                        }
                    }
                }
            }
        }
        
        // Drop the store to ensure everything is flushed
        drop(store);
        
        // Send captured stdout
        if let Some(stdout_bytes) = stdout.try_into_inner() {
            if !stdout_bytes.is_empty() {
                let _ = output_tx.send((OutputType::Stdout, stdout_bytes.to_vec())).await;
            }
        }
        
        // Send captured stderr
        if let Some(stderr_bytes) = stderr.try_into_inner() {
            if !stderr_bytes.is_empty() {
                let _ = output_tx.send((OutputType::Stderr, stderr_bytes.to_vec())).await;
            }
        }

        Ok(())
    }
    
    async fn run_standard_app(
        engine: Engine,
        module: Module,
        output_tx: mpsc::Sender<(OutputType, Vec<u8>)>,
        stop_rx: &mut mpsc::Receiver<()>,
    ) -> anyhow::Result<()> {
        let mut linker = Linker::<()>::new(&engine);
        
        linker.func_wrap("env", "display_send", {
            let output_tx = output_tx.clone();
            move |mut caller: wasmtime::Caller<'_, ()>, ptr: i32, len: i32| {
                let memory = caller.get_export("memory")
                    .and_then(|e| e.into_memory())
                    .ok_or_else(|| anyhow::anyhow!("Failed to get memory"))?;
                
                let data = memory.data(&caller);
                let start = ptr as usize;
                let end = start + len as usize;
                
                if end <= data.len() {
                    let message = data[start..end].to_vec();
                    // Log what we're sending
                    if let Ok(text) = std::str::from_utf8(&message) {
                        info!("WASM output: {}", text.trim());
                    }
                    let output_tx = output_tx.clone();
                    tokio::spawn(async move {
                        let _ = output_tx.send((OutputType::Stdout, message)).await;
                    });
                }
                
                Ok(())
            }
        })?;

        let mut store = Store::new(&engine, ());
        let instance = linker.instantiate(&mut store, &module)?;
        
        let main_func = instance.get_typed_func::<(), ()>(&mut store, "main")?;
        
        info!("Starting WASM app main function");
        
        tokio::select! {
            result = tokio::task::spawn_blocking(move || main_func.call(&mut store, ())) => {
                result??;
                info!("WASM app main function completed");
            }
            _ = stop_rx.recv() => {
                info!("App stop requested");
            }
        }

        Ok(())
    }

    pub async fn stop_app(&self, uuid: Uuid) -> Result<(), AppError> {
        let mut running = self.running_apps.write().await;
        
        if let Some(app) = running.remove(&uuid) {
            let _ = app.stop_tx.send(()).await;
            app.handle.abort();
            Ok(())
        } else {
            Err(AppError::NotRunning(uuid))
        }
    }

    pub async fn is_running(&self, uuid: Uuid) -> bool {
        self.running_apps.read().await.contains_key(&uuid)
    }

    pub async fn get_running_apps(&self) -> Vec<(Uuid, u32)> {
        self.running_apps.read().await
            .iter()
            .map(|(uuid, app)| (*uuid, app.pid))
            .collect()
    }
}