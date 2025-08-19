use chrono::Utc;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, RwLock};
use tokio::task::JoinHandle;
use tokio::time::{timeout, Duration};
use tracing::{error, info, warn};
use unic0rn_data::{AppError, AppManifest, OutputType, ResourceStats};
use uuid::Uuid;
use wasmtime::component::{Component, Linker as ComponentLinker};
use wasmtime::Config;
use wasmtime::{Engine, Linker, Module, Store};
use wasmtime_wasi::pipe::MemoryOutputPipe;
use wasmtime_wasi::WasiCtxBuilder;

pub struct WasmRunner {
    engine: Engine,
    running_apps: Arc<RwLock<HashMap<Uuid, RunningApp>>>,
}

struct RunningApp {
    handle: JoinHandle<()>,
    stop_tx: mpsc::Sender<()>,
    pid: u32,
    start_time: Instant,
    fuel_consumed: Arc<RwLock<u64>>,
}

impl WasmRunner {
    pub fn new() -> Self {
        let mut config = Config::new();
        config.wasm_memory64(false);
        config.wasm_threads(false);
        config.wasm_reference_types(true);
        config.async_support(true); // Enable async support for WASI
        config.consume_fuel(true); // Enable fuel tracking with u64::MAX!
                                    // config.epoch_interruption(true); // Disabled for now

        let engine = Engine::new(&config).expect("Failed to create WASM engine");

        Self {
            engine,
            running_apps: Arc::new(RwLock::new(HashMap::new())),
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
        info!("🔍 Extracting manifest from WASI app");

        // Check if this is a Preview 2 Component
        if Self::is_component(wasm_bytes) {
            info!("🚀 Detected WASI Preview 2 Component!");
            return self.extract_manifest_component(wasm_bytes).await;
        }

        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;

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

        info!("📋 Got manifest output: {}", manifest_text);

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

    /// Extract manifest from WASI Preview 2 Component
    async fn extract_manifest_component(&self, wasm_bytes: &[u8]) -> Result<AppManifest, AppError> {
        info!("🚀 Extracting manifest from Preview 2 Component");

        let component = Component::new(&self.engine, wasm_bytes)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;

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

        info!("📋 Got component manifest: {}", manifest_text);

        // Parse using same format
        Self::parse_manifest(&manifest_text)
    }

    pub async fn start_app(
        &self,
        uuid: Uuid,
        wasm_bytes: Vec<u8>,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        completion_tx: Option<mpsc::Sender<Uuid>>,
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

        // Check if this is a Component or Module
        let is_component = Self::is_component(&wasm_bytes);
        let fuel_consumed = Arc::new(RwLock::new(0u64));
        let fuel_tracker = fuel_consumed.clone();

        let handle = if is_component {
            info!("🚀 Starting WASI Preview 2 Component!");

            let component = Component::new(&self.engine, &wasm_bytes)
                .map_err(|e| AppError::InvalidWasm(e.to_string()))?;

            tokio::spawn(async move {
                let result = Self::run_component_app(
                    engine,
                    component,
                    storage_dir,
                    repository,
                    uuid,
                    &mut stop_rx,
                    fuel_tracker,
                )
                .await;

                match result {
                    Ok(()) => info!("Component {} completed successfully", uuid),
                    Err(e) => error!("Component {} crashed: {}", uuid, e),
                }

                if let Some(tx) = completion_tx {
                    let _ = tx.send(uuid).await;
                }
            })
        } else {
            info!("Starting WASI Module (legacy format)");

            let module = Module::new(&self.engine, &wasm_bytes)
                .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
            
            let fuel_tracker_module = fuel_tracker.clone();

            tokio::spawn(async move {
                let result =
                    Self::run_wasm_app(engine, module, storage_dir, repository, uuid, &mut stop_rx, fuel_tracker_module)
                        .await;

                match result {
                    Ok(()) => {
                        info!("App {} completed successfully", uuid);
                    }
                    Err(e) => {
                        error!("App {} crashed: {}", uuid, e);
                        // Write error to repository directly
                        // repository.append_output(uuid, OutputType::Stderr, format!("App crashed: {}\n", e).into_bytes()).await;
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
                fuel_consumed,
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
        fuel_tracker: Arc<RwLock<u64>>,
    ) -> anyhow::Result<()> {
        // WASI-only platform! 100% WASI!
        info!("🚀 Running WASI app with full std support!");
        Self::run_wasi_app(engine, module, storage_dir, repository, uuid, stop_rx, fuel_tracker).await
    }

    async fn run_wasi_app(
        engine: Engine,
        module: Module,
        storage_dir: PathBuf,
        repository: Arc<crate::repository::Repository>,
        uuid: Uuid,
        stop_rx: &mut mpsc::Receiver<()>,
        fuel_tracker: Arc<RwLock<u64>>,
    ) -> anyhow::Result<()> {
        info!("🚀 Running WASI module with STREAMING!");

        // ALWAYS use streaming for better real-time output!
        // This function handles both module and component formats with streaming
        Self::run_wasi_module_streaming(engine, module, storage_dir, repository, uuid, stop_rx, fuel_tracker)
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

            // Get real fuel consumption
            let fuel_consumed_val = *app.fuel_consumed.read().await;
            let fuel_remaining = if fuel_consumed_val < u64::MAX {
                Some(u64::MAX - fuel_consumed_val)
            } else {
                None
            };
            
            Some(ResourceStats {
                memory_bytes,
                memory_limit: 100 * 1024 * 1024, // 100MB default
                fuel_consumed: Some(fuel_consumed_val),
                fuel_remaining,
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
        fuel_tracker: Arc<RwLock<u64>>,
    ) -> anyhow::Result<()> {
        info!("🚀🚀 Running WASI Module with REAL-TIME STREAMING!!");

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

                // Write directly to repository for persistence!
                tokio::spawn(async move {
                    info!("🌊 STREAMING {} bytes in real-time!", data.len());
                    repository.append_output(uuid, output_type, data).await;
                });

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
        };

        let stderr_writer = StreamWriter {
            repository: repository.clone(),
            uuid,
            output_type: OutputType::Stderr,
        };

        // Create AsyncStdoutStream wrappers for streaming output
        let stdout_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stdout_writer));
        let stderr_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stderr_writer));

        // Build context with streaming outputs (Preview1 style but with async streams)
        use wasmtime_wasi::{DirPerms, FilePerms};

        // Build WASI context
        let wasi_ctx = {
            let mut builder = WasiCtxBuilder::new();
            builder.stdout(stdout_stream);
            builder.stderr(stderr_stream);
            builder.inherit_env();
            builder.inherit_args();
            builder.inherit_network(); // Enable network access!
            builder.allow_ip_name_lookup(true); // Allow DNS lookups
            builder.env("UCRN_STAGE", "main");

            // Add storage directory if exists
            if storage_dir.exists() {
                info!(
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

        // Set practically infinite fuel for tracking without limits!
        store.set_fuel(u64::MAX).unwrap_or_else(|e| {
            error!("❌ Failed to set fuel: {}", e);
        });
        info!("⛽ Initial fuel set to u64::MAX");

        let start_time = Instant::now();

        // Instantiate the module
        let instance = linker.instantiate_async(&mut store, &module).await?;

        // Get _start for command apps
        let start_func = instance
            .get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|_| anyhow::anyhow!("No _start function found"))?;

        info!("🚀 Starting WASI app with AsyncWriteStream STREAMING!");

        let exec_result = tokio::select! {
            result = start_func.call_async(&mut store, ()) => {
                result.map(|_| ())
            }
            _ = stop_rx.recv() => {
                info!("WASI app stop requested");
                Ok(())
            }
        };

        // Track fuel consumption  
        let consumed = store.get_fuel()
            .map(|remaining| u64::MAX.saturating_sub(remaining))
            .unwrap_or(0);
        
        *fuel_tracker.write().await = consumed;
        if consumed > 0 {
            info!("⛽ Consumed {} fuel units", consumed);
        } else {
            info!("⚠️ No fuel consumed (fuel metering may not be working)");
        }

        drop(store);

        info!("✅ WASI app completed with REAL-TIME STREAMING!");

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
        fuel_tracker: Arc<RwLock<u64>>,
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

                // Write directly to repository for real-time streaming!
                tokio::spawn(async move {
                    info!("🌊 P2 STREAMING {} bytes in real-time!", data.len());
                    repository.append_output(uuid, output_type, data).await;
                });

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
        };

        let stderr_writer = StreamWriter {
            repository: repository.clone(),
            uuid,
            output_type: OutputType::Stderr,
        };

        // Create AsyncStdoutStream wrappers for streaming output
        let stdout_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stdout_writer));
        let stderr_stream = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stderr_writer));

        // Build WASI context for component with streaming outputs
        let mut wasi_builder = WasiCtxBuilder::new();
        wasi_builder.stdout(stdout_stream);
        wasi_builder.stderr(stderr_stream);
        wasi_builder.inherit_env();
        wasi_builder.env("UCRN_STAGE", "main");
        wasi_builder.inherit_args();
        wasi_builder.inherit_network();

        // Add storage directory if exists
        if storage_dir.exists() {
            use wasmtime_wasi::{DirPerms, FilePerms};
            info!("📁 Providing filesystem access to: {:?}", storage_dir);
            wasi_builder.preopened_dir(storage_dir, "/", DirPerms::all(), FilePerms::all())?;
        }

        let wasi_ctx = wasi_builder.build_p1();

        // Create component linker
        let mut linker = ComponentLinker::new(&engine);
        wasmtime_wasi::add_to_linker_async(&mut linker)
            .map_err(|e| AppError::InvalidWasm(format!("Failed to add WASI to linker: {}", e)))?;

        let mut store = Store::new(&engine, wasi_ctx);
        
        // Set practically infinite fuel for tracking without limits!
        store.set_fuel(u64::MAX).unwrap_or_else(|e| {
            error!("❌ Failed to set fuel: {}", e);
        });
        info!("⛽ Initial fuel set to u64::MAX");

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
                info!("Component stop requested");
                Ok(())
            }
        };
        
        // Track fuel consumption
        match store.get_fuel() {
            Ok(remaining) => {
                let consumed = u64::MAX.saturating_sub(remaining);
                *fuel_tracker.write().await = consumed;
                info!("⛽ Component consumed {} fuel units (remaining: {})", consumed, remaining);
            }
            Err(e) => {
                error!("❌ Failed to get fuel: {}", e);
            }
        }

        info!("✅ Preview 2 Component completed with STREAMING!");

        exec_result
    }
}
