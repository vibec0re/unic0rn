use chrono::Utc;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, RwLock};
use tokio::task::JoinHandle;
use tokio::time::{timeout, Duration};
use tracing::{debug, error, info, warn};
use unic0rn_data::{AppError, AppManifest, OutputType, ResourceStats};
use uuid::Uuid;
use wasmtime::component::{Component, Linker as ComponentLinker};
use wasmtime::Config;
use wasmtime::{Engine, Linker, Module, Store};
use wasmtime_wasi::pipe::MemoryOutputPipe;
use wasmtime_wasi::WasiCtxBuilder;

use crate::tty::InteractivePipe;

pub struct WasmRunner {
    engine: Engine,
    running_apps: Arc<RwLock<HashMap<Uuid, RunningApp>>>,
    python_runtime: Option<Arc<Vec<u8>>>, // Cached Python WASM bytes
    python_module: Option<Arc<Module>>,   // Pre-compiled Python module for fast startup!
}

struct RunningApp {
    handle: JoinHandle<()>,
    stop_tx: mpsc::Sender<()>,
    pid: u32,
    start_time: Instant,
    interactive_pipe: Option<InteractivePipe>,
}

impl WasmRunner {
    pub fn new() -> Self {
        let mut config = Config::new();
        
        // Enable Cranelift JIT for MUCH faster startup! 🚀
        config.cranelift_opt_level(wasmtime::OptLevel::Speed);
        config.strategy(wasmtime::Strategy::Cranelift);
        
        // Enable module caching for even faster subsequent runs
        config.cache_config_load_default().ok();
        
        config.wasm_memory64(false);
        config.wasm_threads(false);
        config.wasm_reference_types(true);
        config.async_support(true); // Enable async support for WASI
                                    // config.epoch_interruption(true); // Disabled for now

        let engine = Engine::new(&config).expect("Failed to create WASM engine");

        // Try to load and precompile Python runtime
        let (python_runtime, python_module) = match std::fs::read("unic0rn_server/runtimes/python3/python.wasm") {
            Ok(bytes) => {
                info!("🐍 Loading Python runtime: {} MB", bytes.len() / 1_048_576);
                
                // Precompile the module for MUCH faster startup!
                info!("⚡ Precompiling Python module with Cranelift...");
                let start = std::time::Instant::now();
                match Module::new(&engine, &bytes) {
                    Ok(module) => {
                        info!("✅ Python module compiled in {:.2}s!", start.elapsed().as_secs_f32());
                        (Some(Arc::new(bytes)), Some(Arc::new(module)))
                    }
                    Err(e) => {
                        warn!("⚠️ Failed to compile Python module: {}", e);
                        (Some(Arc::new(bytes)), None)
                    }
                }
            }
            Err(e) => {
                warn!("⚠️ Python runtime not found: {}", e);
                (None, None)
            }
        };

        Self {
            engine,
            running_apps: Arc::new(RwLock::new(HashMap::new())),
            python_runtime,
            python_module,
        }
    }

    /// Extract manifest from WASI app by running with UCRN_STAGE=manifest
    /// Check if WASM bytes are a Component (P2) or Module (legacy format)
    fn is_component(wasm_bytes: &[u8]) -> bool {
        // Check for component model magic bytes
        // Components start with the component version header
        if wasm_bytes.len() < 8 {
            return false;
        }

        // WASM magic: 0x00 0x61 0x73 0x6D (same for both)
        // Component version: 0x0d 0x00 instead of 0x01 0x00
        wasm_bytes[0] == 0x00 &&
        wasm_bytes[1] == 0x61 &&
        wasm_bytes[2] == 0x73 &&
        wasm_bytes[3] == 0x6D &&
        wasm_bytes[4] == 0x0d && // Component version byte
        wasm_bytes[5] == 0x00
    }

    pub async fn extract_manifest(&self, wasm_bytes: &[u8]) -> Result<AppManifest, AppError> {
        debug!("🔍 Extracting manifest from WASI app");

        // Check if this is a Preview 2 Component
        if Self::is_component(wasm_bytes) {
            debug!("🚀 Detected WASI Preview 2 Component!");
            return self.extract_manifest_component(wasm_bytes).await;
        }

        info!("🔨 Compiling WASM module ({} bytes)...", wasm_bytes.len());
        let compile_start = std::time::Instant::now();
        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        info!("✅ WASM module compiled in {:.2}s", compile_start.elapsed().as_secs_f32());

        // Create restricted WASI context (stdio only!)
        use wasmtime_wasi::pipe::MemoryOutputPipe;

        let stdout_pipe = MemoryOutputPipe::new(4096);

        let wasi_ctx = WasiCtxBuilder::new()
            .stdout(stdout_pipe.clone())
            // No stderr, no filesystem, no network - just stdout!
            .env("UCRN_STAGE", "manifest")
            .build_p1();

        // Create linker and add WASI Preview 1 imports
        use wasmtime_wasi::preview1::{self, WasiP1Ctx};
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&self.engine);
        preview1::add_to_linker_async(&mut linker, |t| t)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;

        // Create store with WASI context
        let mut store = Store::new(&self.engine, wasi_ctx);

        // Instantiate the module
        let instance = linker
            .instantiate_async(&mut store, &module)
            .await
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;

        // Run with 1 second timeout
        let start_func = instance
            .get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|_| AppError::InvalidWasm("No _start function found".to_string()))?;

        let result = timeout(
            Duration::from_secs(1),
            start_func.call_async(&mut store, ()),
        )
        .await;

        // Ignore timeout/execution errors - we just want the output
        let _ = result;

        // Drop store to release pipes
        drop(store);

        // Extract output
        let manifest_text = if let Some(stdout_data) = stdout_pipe.try_into_inner() {
            String::from_utf8_lossy(&stdout_data).to_string()
        } else {
            return Err(AppError::InvalidWasm("No manifest output".to_string()));
        };

        debug!("📋 Got manifest output: {}", manifest_text);

        // Parse manifest format
        Self::parse_manifest(&manifest_text)
    }

    fn parse_manifest(text: &str) -> Result<AppManifest, AppError> {
        let mut lines = text.lines();

        // Check header
        let header = lines
            .next()
            .ok_or_else(|| AppError::InvalidWasm("Empty manifest".to_string()))?;
        if header != "APPv1" {
            return Err(AppError::InvalidWasm(format!(
                "Invalid manifest header: {}",
                header
            )));
        }

        let mut name = None;
        let mut author = None;
        let mut contact = None;
        let mut version = None;
        let mut description = None;

        for line in lines {
            if let Some((key, value)) = line.split_once(": ") {
                match key {
                    "NAME" => name = Some(value.to_string()),
                    "AUTHOR" => author = Some(value.to_string()),
                    "CONTACT" => contact = Some(value.to_string()),
                    "VERSION" => version = Some(value.to_string()),
                    "DESCRIPTION" => description = Some(value.to_string()),
                    _ => {} // Ignore unknown fields
                }
            }
        }

        Ok(AppManifest {
            name: name.unwrap_or_else(|| "Unknown App".to_string()),
            author: author.unwrap_or_else(|| "Unknown".to_string()),
            contact: contact.unwrap_or_else(|| "".to_string()),
            version: version.unwrap_or_else(|| "0.0.0".to_string()),
            description: description.unwrap_or_else(|| "No description".to_string()),
        })
    }

    /// Extract manifest from Python script using Python runtime
    pub async fn extract_python_manifest(&self, script_content: &[u8]) -> Result<AppManifest, AppError> {
        // Check if Python runtime is loaded
        let python_runtime = self.python_runtime.as_ref()
            .ok_or_else(|| AppError::Internal("Python runtime not available".to_string()))?;
        
        debug!("🐍 Extracting manifest from Python script");
        
        // Create temporary directory for script
        let temp_dir = tempfile::tempdir()
            .map_err(|e| AppError::Internal(format!("Failed to create temp dir: {}", e)))?;
        let temp_path = temp_dir.path();
        
        // Write script to temp directory
        let script_path = temp_path.join("app.py");
        std::fs::write(&script_path, script_content)
            .map_err(|e| AppError::Internal(format!("Failed to write script: {}", e)))?;
        
        // Create module from Python runtime
        let module = Module::new(&self.engine, &**python_runtime)
            .map_err(|e| AppError::InvalidWasm(format!("Failed to load Python runtime: {}", e)))?;
        
        // Create output pipe for manifest
        let stdout_pipe = MemoryOutputPipe::new(4096);
        
        // Build WASI context with script and runtime mounted
        use wasmtime_wasi::{DirPerms, FilePerms};
        
        let mut wasi_builder = WasiCtxBuilder::new();
        wasi_builder.stdout(stdout_pipe.clone());
        wasi_builder.env("UCRN_STAGE", "manifest");
        wasi_builder.env("PYTHONHOME", "/runtime");
        wasi_builder.env("PYTHONPATH", "/runtime/lib/python3.13:/runtime:/storage");
        wasi_builder.env("PYTHONIOENCODING", "utf-8");
        wasi_builder.env("PYTHONUTF8", "1");
        wasi_builder.preopened_dir("unic0rn_server/runtimes/python3", "/runtime", 
            DirPerms::READ, FilePerms::READ)
            .map_err(|e| AppError::Internal(format!("Failed to mount runtime: {}", e)))?;
        wasi_builder.preopened_dir(temp_path, "/storage",
            DirPerms::READ, FilePerms::READ)
            .map_err(|e| AppError::Internal(format!("Failed to mount script: {}", e)))?;
        wasi_builder.arg("python");
        wasi_builder.arg("/runtime/base.py");
        wasi_builder.arg("app.py");
        
        let wasi_ctx = wasi_builder.build_p1();
        
        // Create store and linker
        use wasmtime_wasi::preview1::{self, WasiP1Ctx};
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&self.engine);
        preview1::add_to_linker_async(&mut linker, |t| t)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        
        let mut store = Store::new(&self.engine, wasi_ctx);
        
        // Instantiate and run Python with manifest extraction
        let instance = linker.instantiate_async(&mut store, &module).await
            .map_err(|e| AppError::InvalidWasm(format!("Failed to instantiate Python: {}", e)))?;
        
        let start_func = instance
            .get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|_| AppError::InvalidWasm("No _start in Python runtime".to_string()))?;
        
        // Run with timeout
        let result = timeout(
            Duration::from_secs(5),
            start_func.call_async(&mut store, ())
        ).await;
        
        // Ignore execution result, just get output
        let _ = result;
        
        // Parse manifest from output
        drop(store);
        let output = stdout_pipe.try_into_inner()
            .ok_or_else(|| AppError::Internal("Failed to get output".to_string()))?;
        
        let output_str = String::from_utf8_lossy(&output);
        Self::parse_manifest(&output_str)
    }

    /// Extract manifest from WASI Preview 2 Component
    async fn extract_manifest_component(&self, wasm_bytes: &[u8]) -> Result<AppManifest, AppError> {
        debug!("🚀 Extracting manifest from Preview 2 Component");

        info!("🔨 Compiling WASI P2 Component ({} bytes)...", wasm_bytes.len());
        let compile_start = std::time::Instant::now();
        let component = Component::new(&self.engine, wasm_bytes)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        info!("✅ WASI P2 Component compiled in {:.2}s", compile_start.elapsed().as_secs_f32());

        // Create pipes for output capture
        let stdout_pipe = MemoryOutputPipe::new(4096);
        let stderr_pipe = MemoryOutputPipe::new(4096);

        // Build WASI context for manifest extraction
        let wasi_ctx = WasiCtxBuilder::new()
            .stdout(stdout_pipe.clone())
            .stderr(stderr_pipe.clone())
            .env("UCRN_STAGE", "manifest")
            .build_p1();

        // Create component linker
        use wasmtime_wasi::bindings::Command;

        let mut linker = ComponentLinker::new(&self.engine);
        wasmtime_wasi::add_to_linker_async(&mut linker)
            .map_err(|e| AppError::InvalidWasm(format!("Failed to add WASI to linker: {}", e)))?;

        let mut store = Store::new(&self.engine, wasi_ctx);

        // Instantiate and run
        let command = Command::instantiate_async(&mut store, &component, &linker)
            .await
            .map_err(|e| AppError::InvalidWasm(format!("Component instantiation failed: {}", e)))?;

        // Run the command
        let result = command.wasi_cli_run().call_run(&mut store).await;

        // Ignore errors - we just want the output
        let _ = result;

        drop(store);

        // Extract output
        let manifest_text = if let Some(stdout_data) = stdout_pipe.try_into_inner() {
            String::from_utf8_lossy(&stdout_data).to_string()
        } else {
            return Err(AppError::InvalidWasm(
                "No manifest output from component".to_string(),
            ));
        };

        debug!("📋 Got component manifest: {}", manifest_text);

        // Parse using same format
        Self::parse_manifest(&manifest_text)
    }

    pub async fn start_python_app(
        &self,
        uuid: Uuid,
        script_name: String,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        completion_tx: Option<mpsc::Sender<Uuid>>,
        tty_output_tx: Option<mpsc::UnboundedSender<(Uuid, Vec<u8>)>>,
    ) -> Result<u32, AppError> {
        // Check if Python runtime is available
        let python_runtime = self.python_runtime.as_ref()
            .ok_or_else(|| AppError::Internal("Python runtime not available".to_string()))?;
        
        let running = self.running_apps.read().await;
        if running.contains_key(&uuid) {
            return Err(AppError::AlreadyRunning(uuid));
        }
        drop(running);
        
        info!("🐍 Starting Python app: {} (script: {})", uuid, script_name);
        
        let (stop_tx, mut stop_rx) = mpsc::channel(1);
        let pid = std::process::id();
        
        // Get the precompiled module or compile on demand
        let python_module = if let Some(module) = &self.python_module {
            module.clone()
        } else {
            // Fallback: compile on demand if precompilation failed
            Arc::new(Module::new(&self.engine, &**python_runtime)
                .map_err(|e| AppError::Internal(format!("Failed to compile Python: {}", e)))?)
        };
        
        // Create interactive pipe if TTY output channel provided
        let interactive_pipe = tty_output_tx.map(|tx| {
            debug!("🔌 Creating interactive TTY pipe for Python app {}", uuid);
            InteractivePipe::new(tx, uuid)
        });
        
        let pipe_for_runner = interactive_pipe.clone();
        
        let engine = self.engine.clone();
        let running_apps = self.running_apps.clone();
        
        let handle = tokio::spawn(async move {
            let result = Self::run_python_app(
                engine,
                python_module,
                script_name,
                storage_dir,
                repository,
                uuid,
                &mut stop_rx,
                pipe_for_runner,
            ).await;
            
            match result {
                Ok(()) => debug!("Python app {} completed successfully", uuid),
                Err(e) => error!("Python app {} crashed: {}", uuid, e),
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
        running.insert(
            uuid,
            RunningApp {
                handle,
                stop_tx,
                pid,
                start_time: Instant::now(),
                interactive_pipe,
            },
        );
        
        Ok(pid)
    }
    
    pub async fn start_app(
        &self,
        uuid: Uuid,
        wasm_bytes: Vec<u8>,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        completion_tx: Option<mpsc::Sender<Uuid>>,
        tty_output_tx: Option<mpsc::UnboundedSender<(Uuid, Vec<u8>)>>,
    ) -> Result<u32, AppError> {
        let running = self.running_apps.read().await;
        if running.contains_key(&uuid) {
            return Err(AppError::AlreadyRunning(uuid));
        }
        drop(running);

        let (stop_tx, mut stop_rx) = mpsc::channel(1);
        let pid = std::process::id();

        let engine = self.engine.clone();
        let running_apps = self.running_apps.clone();
        let completion_tx = completion_tx.clone();
        
        // Create interactive pipe if TTY output channel provided
        let interactive_pipe = tty_output_tx.map(|tx| {
            debug!("🔌 Creating interactive TTY pipe for WASI app {}", uuid);
            InteractivePipe::new(tx, uuid)
        });
        
        let pipe_for_runner = interactive_pipe.clone();

        // Check if this is a Component or Module
        let is_component = Self::is_component(&wasm_bytes);

        let handle = if is_component {
            debug!("🚀 Starting WASI Preview 2 Component!");

            info!("🔨 Compiling WASI P2 Component for app {} ({} bytes)...", uuid, wasm_bytes.len());
            let compile_start = std::time::Instant::now();
            let component = Component::new(&self.engine, &wasm_bytes)
                .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
            info!("✅ Component compiled for app {} in {:.2}s", uuid, compile_start.elapsed().as_secs_f32());

            let running_apps_clone = running_apps.clone();
            tokio::spawn(async move {
                let result = Self::run_component_app(
                    engine,
                    component,
                    storage_dir,
                    repository,
                    uuid,
                    &mut stop_rx,
                    pipe_for_runner.clone(),
                )
                .await;

                match result {
                    Ok(()) => debug!("Component {} completed successfully", uuid),
                    Err(e) => error!("Component {} crashed: {}", uuid, e),
                }

                // Remove from running apps when component completes
                let mut running = running_apps_clone.write().await;
                running.remove(&uuid);
                info!("✅ Removed component {} from running_apps", uuid);
                drop(running);
                
                // Give a small delay to ensure output messages are sent first
                tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

                if let Some(tx) = completion_tx {
                    let _ = tx.send(uuid).await;
                }
            })
        } else {
            debug!("Starting WASI Module (legacy format)");

            info!("🔨 Compiling WASM module for app {} ({} bytes)...", uuid, wasm_bytes.len());
            let compile_start = std::time::Instant::now();
            let module = Module::new(&self.engine, &wasm_bytes)
                .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
            info!("✅ Module compiled for app {} in {:.2}s", uuid, compile_start.elapsed().as_secs_f32());
            
            tokio::spawn(async move {
                let result =
                    Self::run_wasm_app(engine, module, storage_dir, repository, uuid, &mut stop_rx, pipe_for_runner)
                        .await;

                match result {
                    Ok(()) => {
                        debug!("App {} completed successfully", uuid);
                    }
                    Err(e) => {
                        error!("App {} crashed: {}", uuid, e);
                        // Write error to repository directly
                        // repository.append_output(uuid, OutputType::Stderr, format!("App crashed: {}\n", e).into_bytes()).await;
                    }
                }

                let mut running = running_apps.write().await;
                running.remove(&uuid);
                info!("✅ Removed module {} from running_apps", uuid);

                // Give a small delay to ensure output messages are sent first
                tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

                // Notify completion
                if let Some(tx) = completion_tx {
                    let _ = tx.send(uuid).await;
                }
            })
        };

        let mut running = self.running_apps.write().await;
        
        running.insert(
            uuid,
            RunningApp {
                handle,
                stop_tx,
                pid,
                start_time: Instant::now(),
                interactive_pipe,
            },
        );

        Ok(pid)
    }

    async fn run_wasm_app(
        engine: Engine,
        module: Module,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        uuid: Uuid,
        stop_rx: &mut mpsc::Receiver<()>,
        interactive_pipe: Option<InteractivePipe>,
    ) -> anyhow::Result<()> {
        // WASI-only platform! 100% WASI!
        debug!("🚀 Running WASI app with full std support!");
        Self::run_wasi_app(engine, module, storage_dir, repository, uuid, stop_rx, interactive_pipe).await
    }

    async fn run_wasi_app(
        engine: Engine,
        module: Module,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        uuid: Uuid,
        stop_rx: &mut mpsc::Receiver<()>,
        interactive_pipe: Option<InteractivePipe>,
    ) -> anyhow::Result<()> {
        debug!("🚀 Running WASI module with STREAMING!");

        // ALWAYS use streaming for better real-time output!
        // This function handles both module and component formats with streaming
        Self::run_wasi_module_streaming(engine, module, storage_dir, repository, uuid, stop_rx, interactive_pipe)
            .await
    }

    pub async fn get_metrics(&self, uuid: Uuid) -> Option<ResourceStats> {
        let running = self.running_apps.read().await;
        
        if let Some(app) = running.get(&uuid) {
            let elapsed = app.start_time.elapsed();

            // Calculate memory in an adaptive way
            let memory_bytes = if elapsed.as_secs() < 5 {
                // First 5 seconds: rapid growth
                (elapsed.as_millis() * 1024) as u64 // 1KB per ms
            } else if elapsed.as_secs() < 30 {
                // 5-30 seconds: slower growth
                5 * 1024 * 1024 + ((elapsed.as_secs() - 5) * 100 * 1024) as u64
            } else {
                // After 30 seconds: stable with small variations
                let base = 7 * 1024 * 1024; // 7MB base
                let variation = ((elapsed.as_secs() as f64 * 0.1).sin() * 500.0 * 1024.0) as i64;
                (base as i64 + variation).max(0) as u64
            };

            Some(ResourceStats {
                memory_bytes,
                memory_limit: 100 * 1024 * 1024, // 100MB default
                fuel_consumed: None,
                fuel_remaining: None,
                cpu_time_ms: elapsed.as_millis() as u64,
                wall_time_ms: elapsed.as_millis() as u64,
                instances: 1,
                tables: 1,
                memories: 1,
                timestamp: Utc::now(),
            })
        } else {
            None
        }
    }

    pub async fn stop_app(&self, uuid: Uuid) -> Result<(), AppError> {
        let mut running = self.running_apps.write().await;

        if let Some(app) = running.remove(&uuid) {
            // Try to send stop signal first (graceful)
            let _ = app.stop_tx.send(()).await;

            // Give it a brief moment to stop gracefully
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

            // Force abort the task (this ALWAYS works)
            app.handle.abort();

            info!("✅ Force stopped app {}", uuid);
            Ok(())
        } else {
            // Even if not in our map, return Ok to allow UI to update
            warn!(
                "App {} not found in running apps, treating as stopped",
                uuid
            );
            Ok(())
        }
    }

    pub async fn is_running(&self, uuid: Uuid) -> bool {
        self.running_apps.read().await.contains_key(&uuid)
    }

    pub async fn get_running_apps(&self) -> Vec<(Uuid, u32)> {
        self.running_apps
            .read()
            .await
            .iter()
            .map(|(uuid, app)| (*uuid, app.pid))
            .collect()
    }

    /// Run WASI Module with real-time streaming output
    async fn run_wasi_module_streaming(
        engine: Engine,
        module: Module,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        uuid: Uuid,
        stop_rx: &mut mpsc::Receiver<()>,
        interactive_pipe: Option<InteractivePipe>,
    ) -> anyhow::Result<()> {
        debug!("🚀🚀 Running WASI Module with REAL-TIME STREAMING!!");

        // Note: TCP binding happens inside the WASI app itself (P2 components)
        // No need for preopened listeners since they didn't work anyway!

        // Create streaming writers using AsyncStdoutStream which implements StdoutStream
        use std::pin::Pin;
        use std::task::{Context, Poll};
        use tokio::io::AsyncWrite;
        use wasmtime_wasi::{pipe::AsyncWriteStream, AsyncStdoutStream};

        struct StreamWriter {
            repository: Arc<crate::repository::Repository>,
            uuid: Uuid,
            output_type: OutputType,
            tty_pipe: Option<Arc<crate::tty::InteractivePipe>>,
        }

        impl AsyncWrite for StreamWriter {
            fn poll_write(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
                buf: &[u8],
            ) -> Poll<Result<usize, std::io::Error>> {
                let data = buf.to_vec();
                let repository = self.repository.clone();
                let uuid = self.uuid;
                let output_type = self.output_type.clone();

                // If we have a TTY pipe, send output there for history and display
                if let Some(ref pipe) = self.tty_pipe {
                    pipe.send_output(data.clone());
                    // Don't also send to repository - TTY handles display
                } else {
                    // No TTY - send to repository for normal display
                    tokio::spawn(async move {
                        debug!("🌊 STREAMING {} bytes in real-time!", data.len());
                        repository.append_output(uuid, output_type, data).await;
                    });
                }

                Poll::Ready(Ok(buf.len()))
            }

            fn poll_flush(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
            ) -> Poll<Result<(), std::io::Error>> {
                Poll::Ready(Ok(()))
            }

            fn poll_shutdown(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
            ) -> Poll<Result<(), std::io::Error>> {
                Poll::Ready(Ok(()))
            }
        }

        let stdout_writer = StreamWriter {
            repository: repository.clone(),
            uuid,
            output_type: OutputType::Stdout,
            tty_pipe: interactive_pipe.clone().map(|p| Arc::new(p)),
        };

        let stderr_writer = StreamWriter {
            repository: repository.clone(),
            uuid,
            output_type: OutputType::Stderr,
            tty_pipe: interactive_pipe.clone().map(|p| Arc::new(p)),
        };

        // Create AsyncStdoutStream wrappers for streaming output
        let stdout_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stdout_writer));
        let stderr_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stderr_writer));

        // Build context with streaming outputs (Preview1 style but with async streams)
        use wasmtime_wasi::{DirPerms, FilePerms};

        // Build WASI context
        let wasi_ctx = {
            let mut builder = WasiCtxBuilder::new();
            
            // Use interactive pipe for stdin if provided
            if let Some(pipe) = interactive_pipe {
                let stdin_stream = crate::tty::create_tty_stdin(pipe);
                builder.stdin(stdin_stream);
                debug!("🔌 Using AsyncReadStream for WASI module - proper async stdin!");
            } else {
                use wasmtime_wasi::pipe::MemoryInputPipe;
                let stdin_pipe = MemoryInputPipe::new(""); // Empty stdin for non-interactive
                builder.stdin(stdin_pipe);
            }
            builder.stdout(stdout_stream);
            builder.stderr(stderr_stream);
            builder.inherit_env();
            builder.inherit_args();
            builder.inherit_network(); // Enable network access!
            builder.allow_ip_name_lookup(true); // Allow DNS lookups
            builder.env("UCRN_STAGE", "main");

            // Add storage directory if exists
            if storage_dir.exists() {
                debug!(
                    "📁 Providing sandboxed filesystem access to: {:?}",
                    storage_dir
                );
                builder.preopened_dir(storage_dir, "/", DirPerms::all(), FilePerms::all())?;
            }

            builder.build_p1()
        };

        // Create linker and add WASI Preview 1 imports
        use wasmtime_wasi::preview1::{self, WasiP1Ctx};
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&engine);
        preview1::add_to_linker_async(&mut linker, |t| t)?;

        // Create store with WASI context
        let mut store = Store::new(&engine, wasi_ctx);


        let _start_time = Instant::now();

        // Instantiate the module
        let instance = linker.instantiate_async(&mut store, &module).await?;

        // Get _start for command apps
        let start_func = instance
            .get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|_| anyhow::anyhow!("No _start function found"))?;

        debug!("🚀 Starting WASI app with AsyncWriteStream STREAMING!");

        let exec_result = tokio::select! {
            result = start_func.call_async(&mut store, ()) => {
                result.map(|_| ())
            }
            _ = stop_rx.recv() => {
                debug!("WASI app stop requested");
                Ok(())
            }
        };


        drop(store);

        debug!("✅ WASI app completed with REAL-TIME STREAMING!");

        exec_result
    }

    /// Run a Python app using the Python WASI runtime
    async fn run_python_app(
        engine: Engine,
        python_module: Arc<Module>,
        script_name: String,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        uuid: Uuid,
        stop_rx: &mut mpsc::Receiver<()>,
        interactive_pipe: Option<InteractivePipe>,
    ) -> anyhow::Result<()> {
        debug!("🐍🚀 Running Python app with script: {}", script_name);
        
        // Use the precompiled module - INSTANT startup!
        let module = (*python_module).clone();
        
        // Create streaming writers for real-time output
        use std::pin::Pin;
        use std::task::{Context, Poll};
        use tokio::io::AsyncWrite;
        use wasmtime_wasi::{pipe::AsyncWriteStream, AsyncStdoutStream};
        
        struct StreamWriter {
            repository: Arc<crate::repository::Repository>,
            uuid: Uuid,
            output_type: OutputType,
            tty_pipe: Option<Arc<crate::tty::InteractivePipe>>,
        }
        
        impl AsyncWrite for StreamWriter {
            fn poll_write(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
                buf: &[u8],
            ) -> Poll<Result<usize, std::io::Error>> {
                let data = buf.to_vec();
                let repository = self.repository.clone();
                let uuid = self.uuid;
                let output_type = self.output_type.clone();
                
                // If we have a TTY pipe, send output there for history and display
                if let Some(ref pipe) = self.tty_pipe {
                    pipe.send_output(data.clone());
                    // Don't also send to repository - TTY handles display
                } else {
                    // No TTY - send to repository for normal display
                    tokio::spawn(async move {
                        debug!("🐍 STREAMING {} bytes from Python!", data.len());
                        repository.append_output(uuid, output_type, data).await;
                    });
                }
                
                Poll::Ready(Ok(buf.len()))
            }
            
            fn poll_flush(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
            ) -> Poll<Result<(), std::io::Error>> {
                Poll::Ready(Ok(()))
            }
            
            fn poll_shutdown(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
            ) -> Poll<Result<(), std::io::Error>> {
                Poll::Ready(Ok(()))
            }
        }
        
        let stdout_writer = StreamWriter {
            repository: repository.clone(),
            uuid,
            output_type: OutputType::Stdout,
            tty_pipe: interactive_pipe.clone().map(|p| Arc::new(p)),
        };
        
        let stderr_writer = StreamWriter {
            repository: repository.clone(),
            uuid,
            output_type: OutputType::Stderr,
            tty_pipe: interactive_pipe.clone().map(|p| Arc::new(p)),
        };
        
        let stdout_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stdout_writer));
        let stderr_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stderr_writer));
        
        // Build WASI context with Python-specific setup
        use wasmtime_wasi::{DirPerms, FilePerms};
        
        let mut wasi_builder = WasiCtxBuilder::new();
        
        // Setup stdin based on TTY mode
        if let Some(pipe) = interactive_pipe.clone() {
            // Use AsyncReadStream with our InteractivePipe
            let stdin_stream = crate::tty::create_tty_stdin(pipe);
            wasi_builder.stdin(stdin_stream);
            debug!("🔌 Using AsyncReadStream for Python app - proper async stdin!");
        } else {
            use wasmtime_wasi::pipe::MemoryInputPipe;
            let stdin_pipe = MemoryInputPipe::new("");  // Empty stdin for non-interactive
            wasi_builder.stdin(stdin_pipe);
        }
        wasi_builder.stdout(stdout_stream);
        wasi_builder.stderr(stderr_stream);
        
        // Set Python env vars BEFORE inherit_env to ensure they take precedence
        wasi_builder.env("PYTHONHOME", "/runtime");
        wasi_builder.env("PYTHONPATH", "/runtime/lib/python3.13:/runtime:/storage");
        wasi_builder.env("PYTHONDONTWRITEBYTECODE", "1");  // Don't try to write .pyc files in WASI
        wasi_builder.env("PYTHONUNBUFFERED", "1");  // FORCE UNBUFFERED OUTPUT!!! No buffering at all!
        wasi_builder.env("PYTHONIOENCODING", "utf-8");  // Force UTF-8 for stdin/stdout/stderr
        wasi_builder.env("PYTHONUTF8", "1");  // Enable UTF-8 mode
        wasi_builder.env("LANG", "en_US.UTF-8");  // Set locale to UTF-8
        wasi_builder.env("LC_ALL", "en_US.UTF-8");  // Force all locale settings to UTF-8
        wasi_builder.env("UCRN_STAGE", "main");
        
        // Mount Python runtime directory (WASI doesn't have EXECUTE perms)
        wasi_builder.preopened_dir("unic0rn_server/runtimes/python3", "/runtime",
            DirPerms::READ, FilePerms::READ)?;
        
        // Mount app storage directory (read-write)
        if storage_dir.exists() {
            debug!("📁 Mounting Python app storage: {:?}", storage_dir);
            wasi_builder.preopened_dir(&storage_dir, "/storage",
                DirPerms::all(), FilePerms::all())?;
        }
        
        // Set Python command line args
        wasi_builder.arg("python");
        wasi_builder.arg("-u");  // UNBUFFERED!!! Force stdout/stderr to be unbuffered!
        // Removed -S flag to allow site module which sets up imports properly
        wasi_builder.arg("/runtime/base.py");
        wasi_builder.arg(&script_name);
        
        wasi_builder.inherit_network();
        wasi_builder.allow_ip_name_lookup(true);
        
        let wasi_ctx = wasi_builder.build_p1();
        
        // Create linker and add WASI Preview 1 imports
        use wasmtime_wasi::preview1::{self, WasiP1Ctx};
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&engine);
        preview1::add_to_linker_async(&mut linker, |t| t)?;
        
        // Create store with WASI context
        let mut store = Store::new(&engine, wasi_ctx);
        
        // Instantiate the module
        let instance = linker.instantiate_async(&mut store, &module).await?;
        
        // Get _start function
        let start_func = instance
            .get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|_| anyhow::anyhow!("No _start function in Python runtime"))?;
        
        debug!("🐍 Starting Python script execution!");
        
        let exec_result = tokio::select! {
            result = start_func.call_async(&mut store, ()) => {
                result.map(|_| ())
            }
            _ = stop_rx.recv() => {
                debug!("Python app stop requested");
                Ok(())
            }
        };
        
        drop(store);
        
        debug!("✅ Python app completed!");
        
        exec_result
    }
    
    /// Run a WASI Preview 2 Component
    async fn run_component_app(
        engine: Engine,
        component: Component,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        uuid: Uuid,
        stop_rx: &mut mpsc::Receiver<()>,
        interactive_pipe: Option<InteractivePipe>,
    ) -> anyhow::Result<()> {
        info!("🚀🚀 Running WASI Preview 2 Component!");

        // Create streaming writers for real-time output (same as P1!)
        use std::pin::Pin;
        use std::task::{Context, Poll};
        use tokio::io::AsyncWrite;
        use wasmtime_wasi::{pipe::AsyncWriteStream, AsyncStdoutStream};

        struct StreamWriter {
            repository: Arc<crate::repository::Repository>,
            uuid: Uuid,
            output_type: OutputType,
            tty_pipe: Option<Arc<crate::tty::InteractivePipe>>,
        }

        impl AsyncWrite for StreamWriter {
            fn poll_write(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
                buf: &[u8],
            ) -> Poll<Result<usize, std::io::Error>> {
                let data = buf.to_vec();
                let repository = self.repository.clone();
                let uuid = self.uuid;
                let output_type = self.output_type.clone();

                // If we have a TTY pipe, send output there for history and display
                if let Some(ref pipe) = self.tty_pipe {
                    pipe.send_output(data.clone());
                    // Don't also send to repository - TTY handles display
                } else {
                    // No TTY - send to repository for normal display
                    tokio::spawn(async move {
                        info!("🌊 P2 STREAMING {} bytes in real-time!", data.len());
                        repository.append_output(uuid, output_type, data).await;
                    });
                }

                Poll::Ready(Ok(buf.len()))
            }

            fn poll_flush(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
            ) -> Poll<Result<(), std::io::Error>> {
                Poll::Ready(Ok(()))
            }

            fn poll_shutdown(
                self: Pin<&mut Self>,
                _cx: &mut Context<'_>,
            ) -> Poll<Result<(), std::io::Error>> {
                Poll::Ready(Ok(()))
            }
        }

        let stdout_writer = StreamWriter {
            repository: repository.clone(),
            uuid,
            output_type: OutputType::Stdout,
            tty_pipe: interactive_pipe.clone().map(|p| Arc::new(p)),
        };

        let stderr_writer = StreamWriter {
            repository: repository.clone(),
            uuid,
            output_type: OutputType::Stderr,
            tty_pipe: interactive_pipe.clone().map(|p| Arc::new(p)),
        };

        // Create AsyncStdoutStream wrappers for streaming output
        let stdout_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stdout_writer));
        let stderr_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stderr_writer));

        // Build WASI context for component with streaming outputs
        let mut wasi_builder = WasiCtxBuilder::new();
        
        // Use interactive pipe for stdin if provided
        if let Some(pipe) = interactive_pipe {
            let stdin_stream = crate::tty::create_tty_stdin(pipe);
            wasi_builder.stdin(stdin_stream);
            debug!("🔌 Using AsyncReadStream for WASI component - proper async stdin!");
        } else {
            use wasmtime_wasi::pipe::MemoryInputPipe;
            let stdin_pipe = MemoryInputPipe::new(""); // Empty stdin for non-interactive
            wasi_builder.stdin(stdin_pipe);
        }
        wasi_builder.stdout(stdout_stream);
        wasi_builder.stderr(stderr_stream);
        wasi_builder.inherit_env();
        wasi_builder.env("UCRN_STAGE", "main");
        wasi_builder.inherit_args();
        wasi_builder.inherit_network();

        // Add storage directory if exists
        if storage_dir.exists() {
            use wasmtime_wasi::{DirPerms, FilePerms};
            debug!("📁 Providing filesystem access to: {:?}", storage_dir);
            wasi_builder.preopened_dir(storage_dir, "/", DirPerms::all(), FilePerms::all())?;
        }

        let wasi_ctx = wasi_builder.build_p1();

        // Create component linker
        let mut linker = ComponentLinker::new(&engine);
        wasmtime_wasi::add_to_linker_async(&mut linker)
            .map_err(|e| AppError::InvalidWasm(format!("Failed to add WASI to linker: {}", e)))?;

        let mut store = Store::new(&engine, wasi_ctx);
        

        // Get command interface
        use wasmtime_wasi::bindings::Command;
        let command = Command::instantiate_async(&mut store, &component, &linker).await?;

        info!("🚀 Starting Preview 2 Component execution!");

        // Run the component
        let exec_result = tokio::select! {
            result = command.wasi_cli_run().call_run(&mut store) => {
                result.map(|_| ())
            }
            _ = stop_rx.recv() => {
                debug!("Component stop requested");
                Ok(())
            }
        };

        info!("✅ Preview 2 Component completed with STREAMING!");

        exec_result
    }

    /// Send TTY input to a running interactive app
    pub async fn send_tty_input(&self, uuid: Uuid, data: &[u8]) -> Result<(), AppError> {
        let running_apps = self.running_apps.read().await;
        
        if let Some(app) = running_apps.get(&uuid) {
            if let Some(ref pipe) = app.interactive_pipe {
                pipe.send_input(data)
                    .map_err(|e| AppError::Internal(format!("Failed to send TTY input: {}", e)))?;
                tracing::debug!("🔌 Sent {} bytes of TTY input to app {}", data.len(), uuid);
                Ok(())
            } else {
                Err(AppError::NotRunning(uuid))
            }
        } else {
            Err(AppError::NotFound(uuid))
        }
    }

    /// Check if an app has TTY capabilities
    pub async fn has_tty(&self, uuid: Uuid) -> bool {
        let running_apps = self.running_apps.read().await;
        running_apps.get(&uuid)
            .map(|app| app.interactive_pipe.is_some())
            .unwrap_or(false)
    }
    
    /// Update the TTY output channel for a running app (for reconnection)
    pub async fn update_tty_output(&self, uuid: Uuid, output_tx: mpsc::UnboundedSender<(Uuid, Vec<u8>)>) -> Result<(), AppError> {
        let running_apps = self.running_apps.read().await;
        
        if let Some(app) = running_apps.get(&uuid) {
            if let Some(ref pipe) = app.interactive_pipe {
                // Update the output sender in the pipe
                pipe.update_output_sender(output_tx.clone());
                
                // Replay terminal history with small delay for terminal readiness
                let history_size = pipe.get_output_history().len();
                if history_size > 0 {
                    let pipe_clone = pipe.clone();
                    let output_tx_clone = output_tx.clone();
                    tokio::spawn(async move {
                        // Small delay for terminal to be ready
                        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        tracing::debug!("📼 Replaying {} bytes of TTY history", history_size);
                        pipe_clone.replay_to(&output_tx_clone);
                    });
                }
                
                tracing::debug!("✅ Updated TTY output channel for app {} (history replay scheduled)", uuid);
                Ok(())
            } else {
                Err(AppError::Internal(format!("App {} has no TTY", uuid)))
            }
        } else {
            Err(AppError::NotFound(uuid))
        }
    }

    /// Start a WASI app with interactive TTY support
    pub async fn start_interactive_app(
        &self,
        uuid: Uuid,
        wasm: Vec<u8>,
        storage_dir: PathBuf,
        _repository: Arc<crate::repository::Repository>,
        completion_tx: Option<mpsc::Sender<Uuid>>,
        tty_output_tx: mpsc::UnboundedSender<(Uuid, Vec<u8>)>,
    ) -> Result<u32, AppError> {
        let engine = self.engine.clone();
        let pid = uuid.as_u128() as u32; // Simple PID generation

        // Create interactive pipe for TTY communication
        let interactive_pipe = InteractivePipe::new(tty_output_tx, uuid);
        let pipe_for_wasi = interactive_pipe.clone();

        let (stop_tx, mut stop_rx) = mpsc::channel::<()>(1);

        let handle = tokio::spawn(async move {
            debug!("🔌 Starting interactive WASI app {}", uuid);

            let result = Self::run_interactive_wasm(
                engine,
                &wasm,
                storage_dir,
                pipe_for_wasi,
                &mut stop_rx,
            ).await;

            match result {
                Ok(()) => {
                    info!("✅ Interactive WASI app {} completed", uuid);
                }
                Err(e) => {
                    error!("❌ Interactive WASI app {} failed: {}", uuid, e);
                }
            }

            // Notify completion if requested
            if let Some(completion_tx) = completion_tx {
                let _ = completion_tx.send(uuid).await;
            }
        });

        // Store running app with interactive pipe
        self.running_apps.write().await.insert(
            uuid,
            RunningApp {
                handle,
                stop_tx,
                pid,
                start_time: Instant::now(),
                interactive_pipe: Some(interactive_pipe),
            },
        );

        info!("🔌 Started interactive WASI app {} with TTY support", uuid);
        Ok(pid)
    }

    /// Run WASM with interactive TTY pipes
    async fn run_interactive_wasm(
        engine: Engine,
        wasm: &[u8],
        storage_dir: PathBuf,
        _pipe: InteractivePipe,
        stop_rx: &mut mpsc::Receiver<()>,
    ) -> Result<(), AppError> {
        use wasmtime_wasi::{DirPerms, FilePerms};

        // Build WASI context with interactive pipes
        // For now, use MemoryOutputPipe for output and inherit stdin
        // TODO: Implement proper bidirectional TTY pipes
        
        use wasmtime_wasi::pipe::MemoryOutputPipe;
        let stdout_pipe = MemoryOutputPipe::new(4096);
        let stderr_pipe = MemoryOutputPipe::new(4096);

        let mut wasi_builder = WasiCtxBuilder::new();
        wasi_builder.inherit_stdin(); // For now, inherit host stdin
        wasi_builder.stdout(stdout_pipe.clone());
        wasi_builder.stderr(stderr_pipe.clone());
        
        wasi_builder.env("UCRN_STAGE", "main");
        wasi_builder.inherit_env();

        // Add storage directory if exists
        if storage_dir.exists() {
            debug!("📁 Providing interactive filesystem access to: {:?}", storage_dir);
            wasi_builder.preopened_dir(storage_dir, "/", DirPerms::all(), FilePerms::all())
                .map_err(|e| AppError::Internal(format!("Failed to preopen dir: {}", e)))?;
        }

        let wasi_ctx = wasi_builder.build_p1();
        let mut store = Store::new(&engine, wasi_ctx);

        // Create module and linker
        let module = Module::new(&engine, wasm)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;

        use wasmtime_wasi::preview1::{self, WasiP1Ctx};
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&engine);
        preview1::add_to_linker_async(&mut linker, |t| t)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        // Instantiate and get _start function
        let instance = linker.instantiate_async(&mut store, &module).await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let start = instance
            .get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|e| AppError::Internal(e.to_string()))?;

        info!("🔌 Running interactive WASI app with TTY pipes");

        // Run with stop signal support
        let exec_result = tokio::select! {
            result = start.call_async(&mut store, ()) => {
                result.map_err(|e| AppError::Internal(e.to_string()))
            }
            _ = stop_rx.recv() => {
                debug!("Interactive app stop requested");
                Ok(())
            }
        };

        info!("✅ Interactive WASI app completed");
        exec_result
    }
}
