use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use wasmtime::{Engine, Module};
use tracing::{info, warn};

/// Manages language runtimes (Python, Ruby, Node, etc.)
pub struct RuntimeManager {
    engine: Arc<Engine>,
    runtimes: HashMap<String, RuntimeInfo>,
    precompiled_modules: HashMap<String, Arc<Module>>,
}

pub struct RuntimeInfo {
    pub name: String,
    pub display_name: String,
    pub version: String,
    pub wasm_path: PathBuf,
    pub size_mb: u64,
}

impl RuntimeManager {
    pub fn new(runner_config: &crate::config::RunnerConfig) -> Self {
        let engine = Arc::new(crate::runner::create_engine(&crate::config::Config::default()));
        let runtime_dir = Path::new(&runner_config.runtimes);
        Self::with_engine(runtime_dir, engine)
    }
    
    pub fn with_engine(runtime_dir: &Path, engine: Arc<Engine>) -> Self {
        let mut manager = Self {
            engine,
            runtimes: HashMap::new(),
            precompiled_modules: HashMap::new(),
        };
        
        // Load available runtimes
        manager.discover_runtimes(runtime_dir);
        manager
    }
    
    /// Discover and precompile available runtimes
    fn discover_runtimes(&mut self, runtime_dir: &Path) {
        // Check for Python runtime
        let python_path = runtime_dir.join("python3/python.wasm");
        if python_path.exists() {
            if let Ok(bytes) = std::fs::read(&python_path) {
                let size_mb = bytes.len() as u64 / 1_048_576;
                info!("🐍 Found Python runtime: {} MB", size_mb);
                
                // Precompile for fast startup
                let start = std::time::Instant::now();
                match Module::new(&self.engine, &bytes) {
                    Ok(module) => {
                        info!("✅ Python module compiled in {:.2}s", start.elapsed().as_secs_f32());
                        
                        self.precompiled_modules.insert(
                            "python".to_string(),
                            Arc::new(module)
                        );
                        
                        self.runtimes.insert(
                            "python".to_string(),
                            RuntimeInfo {
                                name: "python".to_string(),
                                display_name: "Python".to_string(),
                                version: "3.13".to_string(),
                                wasm_path: python_path,
                                size_mb,
                            }
                        );
                    }
                    Err(e) => {
                        warn!("⚠️ Failed to compile Python module: {}", e);
                    }
                }
            }
        }
        
        // Check for Ruby runtime (future)
        let ruby_path = runtime_dir.join("ruby3/ruby.wasm");
        if ruby_path.exists() {
            info!("💎 Found Ruby runtime (not yet implemented)");
            // TODO: Compile Ruby runtime
        }
        
        // Check for Node runtime (future)
        let node_path = runtime_dir.join("node/node.wasm");
        if node_path.exists() {
            info!("🟢 Found Node.js runtime (not yet implemented)");
            // TODO: Compile Node runtime
        }
        
        info!("📦 Loaded {} runtime(s): {:?}", 
            self.runtimes.len(),
            self.runtimes.keys().collect::<Vec<_>>()
        );
    }
    
    /// Get a precompiled runtime module
    pub fn get_module(&self, runtime: &str) -> Option<Arc<Module>> {
        self.precompiled_modules.get(runtime).cloned()
    }
    
    /// Get runtime info
    pub fn get_info(&self, runtime: &str) -> Option<&RuntimeInfo> {
        self.runtimes.get(runtime)
    }
    
    /// List available runtimes
    pub fn list_available(&self) -> Vec<String> {
        self.runtimes.keys().cloned().collect()
    }
    
    /// Check if a runtime is available
    pub fn is_available(&self, runtime: &str) -> bool {
        self.runtimes.contains_key(runtime)
    }
    
    /// Get Python runtime module (convenience method)
    pub async fn get_python_runtime(&self) -> anyhow::Result<Arc<Module>> {
        self.get_module("python")
            .ok_or_else(|| anyhow::anyhow!("Python runtime not available"))
    }
}