use std::sync::Arc;
use std::time::Duration;
use tokio::time::timeout;
use wasmtime::{Engine, Module, Store, Linker};
use wasmtime::component::Component;
use wasmtime_wasi::pipe::MemoryOutputPipe;
use wasmtime_wasi::WasiCtxBuilder;
use unic0rn_data::AppManifest;
use tracing::{debug, info};

/// Extracts manifests from WASM apps and Python scripts
pub struct ManifestExtractor {
    engine: Arc<Engine>,
    runtime_manager: Arc<super::RuntimeManager>,
}

impl ManifestExtractor {
    pub fn new(runtime_manager: Arc<super::RuntimeManager>) -> Self {
        let engine = Arc::new(super::create_engine(&crate::config::Config::default()));
        Self { engine, runtime_manager }
    }
    
    /// Extract manifest from WASI app by running with UCRN_STAGE=manifest
    pub async fn extract_from_wasm(&self, wasm_bytes: &[u8]) -> Result<AppManifest, String> {
        info!("🔍 Extracting manifest from WASM app...");
        
        // Check if it's a component or module
        let is_component = crate::runner::sandbox::is_wasm_component(wasm_bytes);
        
        if is_component {
            self.extract_from_component(wasm_bytes).await
        } else {
            self.extract_from_module(wasm_bytes).await
        }
    }
    
    /// Extract manifest from WASI P2 Component
    async fn extract_from_component(&self, wasm_bytes: &[u8]) -> Result<AppManifest, String> {
        let component = Component::new(&self.engine, wasm_bytes)
            .map_err(|e| format!("Invalid component: {}", e))?;
        
        let mut linker = wasmtime::component::Linker::new(&self.engine);
        wasmtime_wasi::add_to_linker_async(&mut linker)
            .map_err(|e| format!("Failed to add WASI to linker: {}", e))?;
        
        let stdout = MemoryOutputPipe::new(4096);
        let stderr = MemoryOutputPipe::new(4096);
        
        let wasi_ctx = WasiCtxBuilder::new()
            .env("UCRN_STAGE", "manifest")
            .stdout(stdout.clone())
            .stderr(stderr.clone())
            .build_p1();
        
        let mut store = Store::new(&self.engine, wasi_ctx);
        
        use wasmtime_wasi::bindings::Command;
        let instance = Command::instantiate_async(&mut store, &component, &linker).await
        .map_err(|e| format!("Failed to instantiate: {}", e))?;
        
        // Run with timeout
        let result = timeout(
            Duration::from_secs(2),
            instance.wasi_cli_run().call_run(&mut store)
        ).await;
        
        match result {
            Ok(Ok(Ok(_))) | Ok(Ok(Err(_))) => {
                // App ran (successfully or not), check output
                let output = stdout.contents().into();
                self.parse_manifest_output(&output)
            }
            Ok(Err(e)) => Err(format!("Component execution failed: {}", e)),
            Err(_) => Err("Manifest extraction timed out".to_string()),
        }
    }
    
    /// Extract manifest from WASI P1 Module
    async fn extract_from_module(&self, wasm_bytes: &[u8]) -> Result<AppManifest, String> {
        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|e| format!("Invalid module: {}", e))?;
        
        let mut linker = Linker::new(&self.engine);
        wasmtime_wasi::preview1::add_to_linker_async(&mut linker, |ctx| ctx)
            .map_err(|e| format!("Failed to add WASI to linker: {}", e))?;
        
        let stdout = MemoryOutputPipe::new(4096);
        let stderr = MemoryOutputPipe::new(4096);
        
        let wasi_ctx = WasiCtxBuilder::new()
            .env("UCRN_STAGE", "manifest")
            .stdout(stdout.clone())
            .stderr(stderr.clone())
            .build_p1();
        
        let mut store = Store::new(&self.engine, wasi_ctx);
        
        let instance = linker.instantiate_async(&mut store, &module).await
            .map_err(|e| format!("Failed to instantiate: {}", e))?;
        
        let start = instance.get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|_| "No _start function found".to_string())?;
        
        // Run with timeout
        let result = timeout(
            Duration::from_secs(2),
            start.call_async(&mut store, ())
        ).await;
        
        match result {
            Ok(Ok(_)) | Ok(Err(_)) => {
                // App ran, check output
                let output = stdout.contents().into();
                self.parse_manifest_output(&output)
            }
            Err(_) => Err("Manifest extraction timed out".to_string()),
        }
    }
    
    /// Parse manifest from stdout output
    fn parse_manifest_output(&self, output: &Vec<u8>) -> Result<AppManifest, String> {
        let output_str = String::from_utf8_lossy(output);
        debug!("Manifest extraction output: {}", output_str);
        
        // Check if it's the APPv1 format from unic0rn SDK
        if output_str.starts_with("APPv1") {
            return self.parse_appv1_format(&output_str);
        }
        
        // Otherwise try to parse as JSON
        serde_json::from_str::<AppManifest>(&output_str)
            .map_err(|e| format!("Failed to parse manifest: {}", e))
    }
    
    /// Parse APPv1 format from unic0rn SDK
    fn parse_appv1_format(&self, output: &str) -> Result<AppManifest, String> {
        let mut manifest = AppManifest {
            name: "Unknown".to_string(),
            version: "1.0.0".to_string(),
            author: "Unknown".to_string(),
            description: "".to_string(),
            contact: "".to_string(),
        };
        
        for line in output.lines() {
            if let Some((key, value)) = line.split_once(": ") {
                match key {
                    "NAME" => manifest.name = value.to_string(),
                    "AUTHOR" => manifest.author = value.to_string(),
                    "CONTACT" => manifest.contact = value.to_string(),
                    "VERSION" => manifest.version = value.to_string(),
                    "DESCRIPTION" => manifest.description = value.to_string(),
                    _ => {}
                }
            }
        }
        
        Ok(manifest)
    }
    
    /// Extract manifest from Python script
    pub async fn extract_from_python(
        &self,
        script_content: &[u8],
    ) -> Result<(AppManifest, bool), String> {
        // This would use the Python runtime to extract the manifest
        // For now, we'll parse it directly from the script
        let script_str = String::from_utf8_lossy(script_content);
        
        // Look for @unic0rn.app decorator
        if !script_str.contains("@unic0rn.app") {
            return Err("Python script missing @unic0rn.app decorator".to_string());
        }
        
        // Simple regex to extract manifest fields
        // In production, we'd run Python to properly extract this
        let mut manifest = AppManifest {
            name: "Unknown".to_string(),
            version: "1.0.0".to_string(),
            author: "Unknown".to_string(),
            description: "".to_string(),
            contact: "".to_string(),
        };
        
        // Extract name
        if let Some(cap) = regex::Regex::new(r#"name\s*=\s*["']([^"']+)["']"#)
            .unwrap()
            .captures(&script_str)
        {
            manifest.name = cap[1].to_string();
        }
        
        // Extract author
        if let Some(cap) = regex::Regex::new(r#"author\s*=\s*["']([^"']+)["']"#)
            .unwrap()
            .captures(&script_str)
        {
            manifest.author = cap[1].to_string();
        }
        
        // Extract version
        if let Some(cap) = regex::Regex::new(r#"version\s*=\s*["']([^"']+)["']"#)
            .unwrap()
            .captures(&script_str)
        {
            manifest.version = cap[1].to_string();
        }
        
        // Extract description
        if let Some(cap) = regex::Regex::new(r#"description\s*=\s*["']([^"']+)["']"#)
            .unwrap()
            .captures(&script_str)
        {
            manifest.description = cap[1].to_string();
        }
        
        // Extract auto_restart option
        let auto_restart = regex::Regex::new(r#"auto_restart\s*=\s*(True|true)"#)
            .unwrap()
            .is_match(&script_str);
        
        Ok((manifest, auto_restart))
    }
}