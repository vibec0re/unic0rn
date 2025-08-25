//! Direct execution of WASM components/modules in sandbox
//! Full implementation migrated from runner_old.rs

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::mpsc;
use tracing::{debug, error, info};
use unic0rn_data::{AppError, OutputType};
use uuid::Uuid;
use wasmtime::component::{Component, Linker as ComponentLinker};
use wasmtime::{Engine, Linker, Module, Store};
use wasmtime_wasi::preview1::{self, WasiP1Ctx};
use wasmtime_wasi::WasiCtxBuilder;

use crate::tty::InteractivePipe;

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
    pub async fn execute(
        &self,
        uuid: Uuid,
        wasm_bytes: &[u8],
        storage_dir: std::path::PathBuf,
        repository: Arc<crate::repository::Repository>,
        completion_tx: Option<tokio::sync::mpsc::Sender<Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        info!("⚡ Executing native WASM for app {} with self-contained executor", uuid);
        
        let (stop_tx, mut stop_rx) = mpsc::channel(1);
        let pid = std::process::id();
        
        let engine = self.engine.clone();
        let completion_tx = completion_tx.clone();
        
        // Create interactive pipe if TTY output channel provided
        let interactive_pipe = tty_output_tx.map(|tx| {
            debug!("🔌 Creating interactive TTY pipe for WASI app {}", uuid);
            InteractivePipe::new(tx, uuid)
        });
        
        let pipe_for_runner = interactive_pipe.clone();
        
        // Check if this is a Component or Module
        let is_component = Self::is_component(wasm_bytes);
        
        let handle = if is_component {
            debug!("🚀 Starting WASI Preview 2 Component!");
            
            info!("🔨 Compiling WASI P2 Component for app {} ({} bytes)...", uuid, wasm_bytes.len());
            let compile_start = std::time::Instant::now();
            let component = Component::new(&engine, wasm_bytes)
                .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
            info!("✅ Component compiled for app {} in {:.2}s", uuid, compile_start.elapsed().as_secs_f32());
            
            tokio::spawn(async move {
                let result = Self::run_component_app(
                    (*engine).clone(),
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
            let module = Module::new(&engine, wasm_bytes)
                .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
            info!("✅ Module compiled for app {} in {:.2}s", uuid, compile_start.elapsed().as_secs_f32());
            
            tokio::spawn(async move {
                let result = Self::run_wasi_module_streaming(
                    (*engine).clone(),
                    module,
                    storage_dir,
                    repository,
                    uuid,
                    &mut stop_rx,
                    pipe_for_runner,
                )
                .await;
                
                match result {
                    Ok(()) => debug!("App {} completed successfully", uuid),
                    Err(e) => error!("App {} crashed: {}", uuid, e),
                }
                
                // Give a small delay to ensure output messages are sent first
                tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
                
                // Notify completion
                if let Some(tx) = completion_tx {
                    let _ = tx.send(uuid).await;
                }
            })
        };
        
        // Register with ProcessManager
        self.process_manager.register_app(uuid, handle, stop_tx.clone(), interactive_pipe).await;
        
        Ok(pid)
    }
    
    /// Check if WASM bytes represent a component (vs module)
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
        use wasmtime_wasi::{pipe::AsyncWriteStream, AsyncStdoutStream};
        use crate::streaming::StreamWriter;
        
        let stdout_writer = StreamWriter::new(
            repository.clone(),
            uuid,
            OutputType::Stdout,
            interactive_pipe.clone().map(|p| Arc::new(p)),
        );
        
        let stderr_writer = StreamWriter::new(
            repository.clone(),
            uuid,
            OutputType::Stderr,
            interactive_pipe.clone().map(|p| Arc::new(p)),
        );
        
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
        // DON'T inherit env - it can leak host paths!
        wasi_builder.env("UCRN_STAGE", "main");
        wasi_builder.inherit_args();
        wasi_builder.inherit_network();
        
        // Ensure storage directory exists and mount it (SANDBOXED!)
        if !storage_dir.exists() {
            std::fs::create_dir_all(&storage_dir)?;
            debug!("📁 Created storage directory: {:?}", storage_dir);
        }
        
        use wasmtime_wasi::{DirPerms, FilePerms};
        debug!("📁 Providing SANDBOXED filesystem access to: {:?}", storage_dir);
        wasi_builder.preopened_dir(&storage_dir, "/", DirPerms::all(), FilePerms::all())?;
        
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
    
    /// Run a WASI Preview 1 Module with streaming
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
        use wasmtime_wasi::{pipe::AsyncWriteStream, AsyncStdoutStream};
        use crate::streaming::StreamWriter;
        
        let stdout_writer = StreamWriter::new(
            repository.clone(),
            uuid,
            OutputType::Stdout,
            interactive_pipe.clone().map(|p| Arc::new(p)),
        );
        
        let stderr_writer = StreamWriter::new(
            repository.clone(),
            uuid,
            OutputType::Stderr,
            interactive_pipe.clone().map(|p| Arc::new(p)),
        );
        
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
            // DON'T inherit env - it can leak host paths!
            // Only set specific env vars we need
            builder.inherit_args();
            builder.inherit_network(); // Enable network access!
            builder.allow_ip_name_lookup(true); // Allow DNS lookups
            builder.env("UCRN_STAGE", "main");
            
            // Ensure storage directory exists and mount it
            if !storage_dir.exists() {
                std::fs::create_dir_all(&storage_dir)?;
                debug!("📁 Created storage directory: {:?}", storage_dir);
            }
            
            debug!(
                "📁 Providing SANDBOXED filesystem access to: {:?}",
                storage_dir
            );
            builder.preopened_dir(&storage_dir, "/", DirPerms::all(), FilePerms::all())?;
            
            builder.build_p1()
        };
        
        // Create linker and add WASI Preview 1 imports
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
}