//! Execute scripts through language runtimes (all on WASI!)

use std::sync::Arc;
use std::path::PathBuf;
use uuid::Uuid;
use tracing::{debug, error, info};
use tokio::sync::mpsc;
use wasmtime::{Engine, Linker, Module, Store};
use wasmtime_wasi::WasiCtxBuilder;
use unic0rn_data::{AppError, OutputType};
use crate::tty::InteractivePipe;

pub struct WasiRuntimeExecutor {
    engine: Arc<wasmtime::Engine>,
    config: crate::config::Config,
    process_manager: Arc<crate::runner::ProcessManager>,
    python_runtime: Option<Arc<Vec<u8>>>, // Cached Python WASM bytes
    python_module: Option<Arc<Module>>,   // Pre-compiled Python module for fast startup!
}

impl WasiRuntimeExecutor {
    pub fn new(
        engine: Arc<wasmtime::Engine>,
        config: crate::config::Config,
        process_manager: Arc<crate::runner::ProcessManager>,
    ) -> Self {
        // Load and precompile Python runtime
        let python_path = config.runner.runtimes.join("python3/python.wasm");
        let (python_runtime, python_module) = match std::fs::read(&python_path) {
            Ok(bytes) => {
                info!("🐍 Loading Python runtime: {} MB", bytes.len() / 1_048_576);
                let runtime = Arc::new(bytes);
                
                // Try to precompile the module for instant startup
                let module = match Module::new(&*engine, &*runtime) {
                    Ok(module) => {
                        info!("✅ Python runtime precompiled successfully!");
                        Some(Arc::new(module))
                    }
                    Err(e) => {
                        error!("❌ Failed to precompile Python runtime: {}", e);
                        None
                    }
                };
                
                (Some(runtime), module)
            }
            Err(e) => {
                error!("❌ Failed to load Python runtime from {:?}: {}", python_path, e);
                (None, None)
            }
        };
        
        Self { 
            engine, 
            config, 
            process_manager,
            python_runtime,
            python_module,
        }
    }
    
    /// Execute a Python script through the Python runtime (in WASI sandbox)
    pub async fn execute_python(
        &self,
        uuid: Uuid,
        metadata: &unic0rn_data::AppMetadata,
        storage_dir: std::path::PathBuf,
        repository: Arc<crate::repository::Repository>,
        completion_tx: Option<tokio::sync::mpsc::Sender<Uuid>>,
        tty_output_tx: Option<tokio::sync::mpsc::UnboundedSender<(Uuid, Vec<u8>)>>,
    ) -> Result<u32, unic0rn_data::AppError> {
        // Check if Python runtime is available
        let python_runtime = self.python_runtime.as_ref()
            .ok_or_else(|| AppError::Internal("Python runtime not available".to_string()))?;
        
        info!("🐍 Starting Python app: {} (script: {:?})", uuid, metadata.script_name);
        
        let (stop_tx, mut stop_rx) = mpsc::channel(1);
        
        // Get the precompiled module or compile on demand
        let python_module = if let Some(module) = &self.python_module {
            module.clone()
        } else {
            // Fallback: compile on demand if precompilation failed
            Arc::new(Module::new(&*self.engine, &**python_runtime)
                .map_err(|e| AppError::Internal(format!("Failed to compile Python: {}", e)))?)
        };
        
        // Create interactive pipe if TTY output channel provided
        let interactive_pipe = tty_output_tx.map(|tx| {
            debug!("🔌 Creating interactive TTY pipe for Python app {}", uuid);
            InteractivePipe::new(tx, uuid)
        });
        
        let pipe_for_runner = interactive_pipe.clone();
        
        let engine = self.engine.clone();
        
        // Get script name from metadata
        let script_name = metadata.script_name.as_ref()
            .ok_or_else(|| AppError::Internal("Python app missing script name".to_string()))?
            .clone();
        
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
            
            // Give a small delay to ensure output messages are sent first
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
            
            // Notify completion
            if let Some(tx) = completion_tx {
                let _ = tx.send(uuid).await;
            }
        });
        
        // Register with ProcessManager
        let pid = self.process_manager.register_app(uuid, handle, stop_tx, interactive_pipe).await;
        
        Ok(pid)
    }
    
    /// Run a Python app using the Python WASI runtime
    async fn run_python_app(
        engine: Arc<Engine>,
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
        
        // Ensure storage directory exists and mount it
        if !storage_dir.exists() {
            std::fs::create_dir_all(&storage_dir)?;
            debug!("📁 Created Python storage directory: {:?}", storage_dir);
        }
        
        debug!("📁 Mounting Python app storage (SANDBOXED): {:?}", storage_dir);
        wasi_builder.preopened_dir(&storage_dir, "/storage",
            DirPerms::all(), FilePerms::all())?;
        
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
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&*engine);
        preview1::add_to_linker_async(&mut linker, |t| t)?;
        
        // Create store with WASI context
        let mut store = Store::new(&*engine, wasi_ctx);
        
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
}