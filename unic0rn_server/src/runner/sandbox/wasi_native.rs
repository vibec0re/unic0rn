//! Direct execution of WASM components/modules in sandbox

use std::path::Path;
use std::sync::Arc;
use tokio::time::{timeout, Duration};
use wasmtime::{Engine, Module, Store, Linker};
use wasmtime::component::Component;
use wasmtime_wasi::pipe::MemoryOutputPipe;
use wasmtime_wasi::WasiCtxBuilder;
use uuid::Uuid;
use tracing::{info, debug, error};

use crate::streaming::StreamWriter;
use crate::tty::InteractivePipe;
use unic0rn_data::OutputType;

pub struct NativeExecutor {
    engine: Arc<Engine>,
}

impl NativeExecutor {
    pub fn new(engine: Arc<Engine>) -> Self {
        Self { engine }
    }
    
    /// Execute a native WASM component/module directly
    pub async fn execute(
        &self,
        uuid: Uuid,
        wasm_bytes: &[u8],
        sandbox_dir: &Path,
        repository: Arc<crate::repository::Repository>,
        tty_pipe: Option<Arc<InteractivePipe>>,
        timeout_secs: u64,
    ) -> Result<(), String> {
        info!("⚡ Executing native WASM for app {}", uuid);
        
        // Check if it's a component or module
        if super::is_wasm_component(wasm_bytes) {
            self.execute_component(
                uuid,
                wasm_bytes,
                sandbox_dir,
                repository,
                tty_pipe,
                timeout_secs
            ).await
        } else {
            self.execute_module(
                uuid,
                wasm_bytes,
                sandbox_dir,
                repository,
                tty_pipe,
                timeout_secs
            ).await
        }
    }
    
    /// Execute WASI P2 Component
    async fn execute_component(
        &self,
        uuid: Uuid,
        wasm_bytes: &[u8],
        sandbox_dir: &Path,
        repository: Arc<crate::repository::Repository>,
        tty_pipe: Option<Arc<InteractivePipe>>,
        timeout_secs: u64,
    ) -> Result<(), String> {
        debug!("🔧 Running as WASI P2 Component");
        
        let component = Component::new(&self.engine, wasm_bytes)
            .map_err(|e| format!("Failed to compile component: {}", e))?;
        
        let mut linker = wasmtime::component::Linker::new(&self.engine);
        wasmtime_wasi::add_to_linker_async(&mut linker)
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
        
        // Build WASI context - this is the sandbox!
        let mut wasi_builder = WasiCtxBuilder::new();
        wasi_builder.stdout(stdout);
        wasi_builder.stderr(stderr);
        wasi_builder.preopened_dir(sandbox_dir, "/", wasmtime_wasi::DirPerms::all(), wasmtime_wasi::FilePerms::all())
            .map_err(|e| format!("Failed to preopen dir: {}", e))?;
        wasi_builder.inherit_network();
        wasi_builder.inherit_args();
        let wasi = wasi_builder.build();
        
        let mut store = Store::new(&self.engine, wasi);
        
        use wasmtime_wasi::bindings::Command;
        let instance = Command::instantiate_async(&mut store, &component, &linker).await
        .map_err(|e| format!("Failed to instantiate component: {}", e))?;
        
        // Run with timeout
        let run_future = instance.wasi_cli_run().call_run(&mut store);
        
        match timeout(Duration::from_secs(timeout_secs), run_future).await {
            Ok(Ok(Ok(_))) => {
                info!("✅ Component executed successfully");
                Ok(())
            }
            Ok(Ok(Err(e))) => {
                error!("❌ Component returned error: {}", e);
                Err(format!("Component error: {}", e))
            }
            Ok(Err(e)) => {
                error!("❌ Component execution failed: {}", e);
                Err(format!("Execution failed: {}", e))
            }
            Err(_) => {
                error!("⏱️ Component execution timed out");
                Err("Execution timed out".to_string())
            }
        }
    }
    
    /// Execute WASI P1 Module  
    async fn execute_module(
        &self,
        uuid: Uuid,
        wasm_bytes: &[u8],
        sandbox_dir: &Path,
        repository: Arc<crate::repository::Repository>,
        tty_pipe: Option<Arc<InteractivePipe>>,
        timeout_secs: u64,
    ) -> Result<(), String> {
        debug!("🔧 Running as WASI P1 Module");
        
        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|e| format!("Failed to compile module: {}", e))?;
        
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
        
        // Build WASI context for P1
        let mut wasi_builder = WasiCtxBuilder::new();
        wasi_builder.stdout(stdout);
        wasi_builder.stderr(stderr);
        wasi_builder.preopened_dir(sandbox_dir, "/", wasmtime_wasi::DirPerms::all(), wasmtime_wasi::FilePerms::all())
            .map_err(|e| format!("Failed to preopen dir: {}", e))?;
        wasi_builder.inherit_network();
        wasi_builder.inherit_args();
        let wasi = wasi_builder.build_p1();
        
        let mut store = Store::new(&self.engine, wasi);
        
        let instance = linker.instantiate_async(&mut store, &module).await
            .map_err(|e| format!("Failed to instantiate module: {}", e))?;
        
        let start = instance.get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|_| "No _start function found".to_string())?;
        
        // Run with timeout
        match timeout(Duration::from_secs(timeout_secs), start.call_async(&mut store, ())).await {
            Ok(Ok(_)) => {
                info!("✅ Module executed successfully");
                Ok(())
            }
            Ok(Err(e)) => {
                error!("❌ Module execution failed: {}", e);
                Err(format!("Execution failed: {}", e))
            }
            Err(_) => {
                error!("⏱️ Module execution timed out");
                Err("Execution timed out".to_string())
            }
        }
    }
}