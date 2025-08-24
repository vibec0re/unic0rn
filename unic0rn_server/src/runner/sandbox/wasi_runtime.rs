//! Execute scripts through language runtimes (all on WASI!)

use std::path::Path;
use std::sync::Arc;
use tokio::time::{timeout, Duration};
use wasmtime::{Engine, Module, Store, Linker};
use wasmtime_wasi::pipe::MemoryOutputPipe;
use wasmtime_wasi::WasiCtxBuilder;
use uuid::Uuid;
use tracing::{info, debug, error};

use crate::streaming::StreamWriter;
use crate::tty::InteractivePipe;
use unic0rn_data::OutputType;

pub struct RuntimeExecutor {
    engine: Arc<Engine>,
}

impl RuntimeExecutor {
    pub fn new(engine: Arc<Engine>) -> Self {
        Self { engine }
    }
    
    /// Execute a script through a language runtime (in WASI sandbox)
    pub async fn execute_script(
        &self,
        uuid: Uuid,
        runtime_module: Arc<Module>,
        runtime_name: &str,
        script_path: &Path,
        sandbox_dir: &Path,
        repository: Arc<crate::repository::Repository>,
        tty_pipe: Option<Arc<InteractivePipe>>,
        timeout_secs: u64,
    ) -> Result<(), String> {
        info!("🚀 Executing {} script for app {} via WASI runtime", runtime_name, uuid);
        debug!("Script path: {:?}, Sandbox: {:?}", script_path, sandbox_dir);
        
        use wasmtime_wasi::preview1::{self, WasiP1Ctx};
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&self.engine);
        preview1::add_to_linker_async(&mut linker, |ctx| ctx)
            .map_err(|e| format!("Failed to add WASI to linker: {}", e))?;
        
        // Create output pipes with proper wrapping
        use wasmtime_wasi::{pipe::AsyncWriteStream, AsyncStdoutStream};
        
        let stdout_writer = StreamWriter::new(
            repository.clone(),
            uuid,
            OutputType::Stdout,
            tty_pipe.clone(),
        );
        
        let stderr_writer = StreamWriter::new(
            repository.clone(),
            uuid,
            OutputType::Stderr,
            None,
        );
        
        let stdout = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stdout_writer));
        let stderr = AsyncStdoutStream::new(AsyncWriteStream::new(4096, stderr_writer));
        
        // Build arguments for the interpreter
        let args = match runtime_name {
            "python" => {
                vec![
                    "python".to_string(),
                    "-u".to_string(), // Unbuffered output
                    script_path.to_string_lossy().to_string(),
                ]
            }
            "ruby" => {
                vec![
                    "ruby".to_string(),
                    script_path.to_string_lossy().to_string(),
                ]
            }
            "node" => {
                vec![
                    "node".to_string(),
                    script_path.to_string_lossy().to_string(),
                ]
            }
            _ => {
                vec![
                    runtime_name.to_string(),
                    script_path.to_string_lossy().to_string(),
                ]
            }
        };
        
        debug!("Runtime args: {:?}", args);
        
        // Build WASI context - THE SAME SANDBOX AS NATIVE!
        let mut wasi_builder = WasiCtxBuilder::new();
        wasi_builder.args(&args);
        wasi_builder.stdout(stdout);
        wasi_builder.stderr(stderr);
        wasi_builder.preopened_dir(sandbox_dir, "/", wasmtime_wasi::DirPerms::all(), wasmtime_wasi::FilePerms::all())
            .map_err(|e| format!("Failed to preopen dir: {}", e))?;
        wasi_builder.env("PYTHONPATH", "/lib/python3.13");
        wasi_builder.env("PYTHONUNBUFFERED", "1");
        wasi_builder.inherit_network();
        let wasi = wasi_builder.build_p1();
        
        let mut store = Store::new(&self.engine, wasi);
        
        // Instantiate the runtime (Python/Ruby/etc interpreter)
        let instance = linker.instantiate_async(&mut store, &runtime_module).await
            .map_err(|e| format!("Failed to instantiate {} runtime: {}", runtime_name, e))?;
        
        let start = instance.get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|_| format!("No _start function in {} runtime", runtime_name))?;
        
        // Run the interpreter (which runs the script) with timeout
        info!("🏃 Starting {} interpreter...", runtime_name);
        
        match timeout(Duration::from_secs(timeout_secs), start.call_async(&mut store, ())).await {
            Ok(Ok(_)) => {
                info!("✅ {} script executed successfully", runtime_name);
                Ok(())
            }
            Ok(Err(e)) => {
                error!("❌ {} script execution failed: {}", runtime_name, e);
                Err(format!("{} execution failed: {}", runtime_name, e))
            }
            Err(_) => {
                error!("⏱️ {} script execution timed out", runtime_name);
                Err(format!("{} execution timed out", runtime_name))
            }
        }
    }
}