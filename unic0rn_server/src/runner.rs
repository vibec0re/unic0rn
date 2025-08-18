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
            
            // Give a small delay to ensure output messages are sent first
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
            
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
        // WASI-only platform! 100% WASI!
        info!("🚀 Running WASI app with full std support!");
        Self::run_wasi_app(engine, module, output_tx, stop_rx).await
    }
    
    async fn run_wasi_app(
        engine: Engine,
        module: Module,
        output_tx: mpsc::Sender<(OutputType, Vec<u8>)>,
        stop_rx: &mut mpsc::Receiver<()>,
    ) -> anyhow::Result<()> {
        info!("Running WASI module");
        
        // Capture WASI output with MemoryOutputPipe
        use wasmtime_wasi::pipe::MemoryOutputPipe;
        
        let stdout_pipe = MemoryOutputPipe::new(8192);
        let stderr_pipe = MemoryOutputPipe::new(4096);
        
        let wasi_ctx = WasiCtxBuilder::new()
            .stdout(stdout_pipe.clone())
            .stderr(stderr_pipe.clone())
            .inherit_env()
            .inherit_args()
            .build_p1();

        // Create linker and add WASI Preview 1 imports
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&engine);
        preview1::add_to_linker_async(&mut linker, |t| t)?;

        // Create store with WASI context
        let mut store = Store::new(&engine, wasi_ctx);
        
        // Instantiate the module
        let instance = linker.instantiate_async(&mut store, &module).await?;
        
        // Check if this is a WASI library with run_app, or traditional WASI with _start
        let exec_result = if let Ok(run_app) = instance.get_typed_func::<(), ()>(&mut store, "run_app") {
            // WASI Library mode! Call run_app instead of _start
            info!("🚀 Running WASI Library with run_app function!");
            
            tokio::select! {
                result = run_app.call_async(&mut store, ()) => {
                    result.map(|_| ())
                }
                _ = stop_rx.recv() => {
                    info!("WASI app stop requested");
                    Ok(())
                }
            }
        } else if let Ok(start_func) = instance.get_typed_func::<(), ()>(&mut store, "_start") {
            // Traditional WASI command mode
            info!("Starting WASI app with _start function");
            
            tokio::select! {
                result = start_func.call_async(&mut store, ()) => {
                    result.map(|_| ())
                }
                _ = stop_rx.recv() => {
                    info!("WASI app stop requested");
                    Ok(())
                }
            }
        } else {
            return Err(anyhow::anyhow!("No run_app or _start function found in WASI module"));
        };
        
        // Drop the store to release references to pipes
        drop(store);
        
        // Extract output from MemoryOutputPipe
        if let Some(stdout_data) = stdout_pipe.try_into_inner() {
            info!("📤 Captured stdout: {} bytes", stdout_data.len());
            if !stdout_data.is_empty() {
                let data = stdout_data.to_vec();
                info!("🚀 Sending stdout to client: {:?}", String::from_utf8_lossy(&data));
                let _ = output_tx.send((OutputType::Stdout, data)).await;
            }
        } else {
            info!("⚠️  Could not extract stdout data from pipe");
        }
        if let Some(stderr_data) = stderr_pipe.try_into_inner() {
            info!("📤 Captured stderr: {} bytes", stderr_data.len());
            if !stderr_data.is_empty() {
                let _ = output_tx.send((OutputType::Stderr, stderr_data.to_vec())).await;
            }
        } else {
            info!("⚠️  Could not extract stderr data from pipe");
        }
        
        // No need for completion message - WASI output is complete!
        
        exec_result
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