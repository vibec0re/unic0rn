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
        
        let mut linker = Linker::new(&self.engine);
        wasmtime_wasi::preview1::add_to_linker_async(&mut linker, |ctx| ctx)
            .map_err(|e| format!("Failed to add WASI to linker: {}", e))?;
        
        // Create output pipes
        let stdout = if tty_pipe.is_some() {
            Box::new(StreamWriter::new(
                repository.clone(),
                uuid,
                OutputType::Stdout,
                tty_pipe.clone(),
            )) as Box<dyn wasmtime_wasi::HostOutputStream>
        } else {
            Box::new(MemoryOutputPipe::new(4096))
        };
        
        let stderr = Box::new(StreamWriter::new(
            repository.clone(),
            uuid,
            OutputType::Stderr,
            None,
        ));
        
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
        let wasi = WasiCtxBuilder::new()
            .args(&args)
            .map_err(|e| format!("Failed to set args: {}", e))?
            .stdout(stdout)
            .stderr(stderr)
            .preopened_dir(sandbox_dir, "/", wasmtime_wasi::DirPerms::all(), wasmtime_wasi::FilePerms::all())
            .map_err(|e| format!("Failed to preopen dir: {}", e))?
            .env("PYTHONPATH", "/lib/python3.13")
            .map_err(|e| format!("Failed to set PYTHONPATH: {}", e))?
            .env("PYTHONUNBUFFERED", "1")
            .map_err(|e| format!("Failed to set PYTHONUNBUFFERED: {}", e))?
            .inherit_network()
            .build_p1();
        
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