# 🦄 Dynamic Runtime Detection Plan

## 🎯 Goal
Automatically discover and load language runtimes from the filesystem, making it easy to add new languages without code changes!

## 📁 Current Structure
```
runtimes/
├── python3/           # Python runtime directory
│   ├── python.wasm    # CPython compiled to WASM (28MB)
│   ├── base.py        # Base wrapper script
│   ├── unic0rn.py     # Unic0rn decorator support
│   └── lib/           # Python stdlib
└── (future: ruby/, node/, php/, etc.)
```

## 🏗️ Proposed Architecture

### 1. Runtime Discovery System
```rust
// Runtime manifest that each runtime dir must have
// runtimes/python3/runtime.toml
[runtime]
name = "python3"
version = "3.13"
display_name = "Python 3.13"
wasm_module = "python.wasm"      # The interpreter WASM
entry_script = "base.py"         # Entry point wrapper
file_extensions = ["py", "pyw"]  # Supported extensions
mime_types = ["text/x-python", "application/x-python"]

[detection]
# Rules to detect if uploaded file is for this runtime
shebang_patterns = ["#!/usr/bin/env python", "#!/usr/bin/python"]
magic_bytes = []  # Optional: magic bytes for detection

[execution]
# How to execute user scripts with this runtime
args_template = ["{entry_script}", "{user_script}"]
env_vars = { PYTHONPATH = "./lib" }
```

### 2. Runtime Manager Module
```rust
// unic0rn_server/src/runtime_manager.rs

pub struct RuntimeManager {
    runtimes: HashMap<String, RuntimeInfo>,
    precompiled_modules: HashMap<String, Arc<Module>>,
    engine: Arc<Engine>,
}

pub struct RuntimeInfo {
    name: String,
    display_name: String,
    wasm_path: PathBuf,
    entry_script: Option<PathBuf>,
    file_extensions: Vec<String>,
    mime_types: Vec<String>,
    shebang_patterns: Vec<String>,
    args_template: Vec<String>,
    env_vars: HashMap<String, String>,
}

impl RuntimeManager {
    /// Scan runtimes directory and load all available runtimes
    pub async fn discover_runtimes(runtime_dir: &Path, engine: Arc<Engine>) -> Result<Self> {
        let mut runtimes = HashMap::new();
        let mut modules = HashMap::new();
        
        // Scan each subdirectory
        for entry in std::fs::read_dir(runtime_dir)? {
            let path = entry?.path();
            if !path.is_dir() { continue; }
            
            // Look for runtime.toml
            let manifest_path = path.join("runtime.toml");
            if !manifest_path.exists() { 
                warn!("⚠️ No runtime.toml in {:?}, skipping", path);
                continue;
            }
            
            // Parse runtime manifest
            let manifest = toml::from_str(&std::fs::read_to_string(&manifest_path)?)?;
            let runtime_info = RuntimeInfo::from_manifest(manifest, &path)?;
            
            // Precompile the WASM module for fast startup
            let wasm_bytes = std::fs::read(&runtime_info.wasm_path)?;
            info!("⚡ Precompiling {} runtime ({} MB)...", 
                  runtime_info.display_name, 
                  wasm_bytes.len() / 1_048_576);
            
            let module = Module::new(&engine, &wasm_bytes)?;
            modules.insert(runtime_info.name.clone(), Arc::new(module));
            runtimes.insert(runtime_info.name.clone(), runtime_info);
        }
        
        info!("🎉 Discovered {} runtimes: {:?}", 
              runtimes.len(), 
              runtimes.keys().collect::<Vec<_>>());
        
        Ok(Self { runtimes, precompiled_modules: modules, engine })
    }
    
    /// Detect which runtime should execute a file
    pub fn detect_runtime(&self, filename: &str, content: &[u8]) -> Option<&RuntimeInfo> {
        // 1. Check file extension
        if let Some(ext) = Path::new(filename).extension() {
            let ext_str = ext.to_string_lossy().to_lowercase();
            for runtime in self.runtimes.values() {
                if runtime.file_extensions.contains(&ext_str) {
                    return Some(runtime);
                }
            }
        }
        
        // 2. Check shebang (first line)
        if let Ok(first_line) = std::str::from_utf8(content.split(|&b| b == b'\n').next()?) {
            for runtime in self.runtimes.values() {
                for pattern in &runtime.shebang_patterns {
                    if first_line.starts_with(pattern) {
                        return Some(runtime);
                    }
                }
            }
        }
        
        // 3. Check magic bytes (future)
        
        None
    }
    
    /// Execute a script with the appropriate runtime
    pub async fn execute_script(
        &self,
        runtime_name: &str,
        script_path: &Path,
        sandbox_dir: &Path,
    ) -> Result<Process> {
        let runtime = self.runtimes.get(runtime_name)
            .ok_or("Runtime not found")?;
        let module = self.precompiled_modules.get(runtime_name)
            .ok_or("Module not precompiled")?;
        
        // Build args from template
        let args = runtime.args_template.iter()
            .map(|arg| {
                arg.replace("{entry_script}", &runtime.entry_script.to_string_lossy())
                   .replace("{user_script}", &script_path.to_string_lossy())
            })
            .collect::<Vec<_>>();
        
        // Create WASI context with runtime-specific setup
        let wasi = WasiCtxBuilder::new()
            .args(&args)?
            .envs(&runtime.env_vars)?
            .preopened_dir(sandbox_dir, "/")?
            .build()?;
        
        // Execute!
        ...
    }
}
```

### 3. Adding New Runtimes (Zero Code!)

To add Ruby support:
```bash
# 1. Create runtime directory
mkdir -p runtimes/ruby3/

# 2. Add Ruby WASM interpreter (compiled from CRuby)
cp ruby.wasm runtimes/ruby3/

# 3. Create runtime.toml
cat > runtimes/ruby3/runtime.toml << 'EOF'
[runtime]
name = "ruby3"
version = "3.3"
display_name = "Ruby 3.3"
wasm_module = "ruby.wasm"
entry_script = "base.rb"
file_extensions = ["rb", "ruby"]
mime_types = ["text/x-ruby", "application/x-ruby"]

[detection]
shebang_patterns = ["#!/usr/bin/env ruby", "#!/usr/bin/ruby"]

[execution]
args_template = ["{entry_script}", "{user_script}"]
env_vars = { RUBYLIB = "./lib" }
EOF

# 4. Restart server - Ruby support auto-detected! 🎉
```

### 4. Benefits

1. **Zero Code Changes**: Add new languages by dropping files
2. **Fast Startup**: Precompiled modules cached at server start
3. **Auto-Detection**: Smart detection based on extension/shebang
4. **Consistent Sandbox**: All runtimes use same WASI security
5. **Easy Updates**: Replace runtime WASM to update language version
6. **Custom Runtimes**: Users can add domain-specific languages!

## 📋 Implementation Tasks

### Phase 1: Core Discovery
- [ ] Create runtime.toml schema
- [ ] Build RuntimeManager with discovery logic
- [ ] Add detection logic (extension, shebang)
- [ ] Integrate with existing runner.rs

### Phase 2: Python Migration
- [ ] Create python3/runtime.toml
- [ ] Remove hardcoded Python logic from runner.rs
- [ ] Test Python execution through new system

### Phase 3: Enhanced Features
- [ ] Add runtime health checks
- [ ] Support runtime-specific resource limits
- [ ] Add runtime metrics (startup time, memory)
- [ ] Hot-reload runtimes without server restart

### Phase 4: More Languages!
- [ ] Add Ruby support (ruby.wasm)
- [ ] Add Node.js support (node.wasm)
- [ ] Add PHP support (php.wasm)
- [ ] Add Lua support (lua.wasm)

## 🔥 Quick Win Implementation

Start with a simple version:
```rust
// Quick prototype in runner.rs
impl WasmRunner {
    fn load_runtimes(runtime_dir: &Path) -> HashMap<String, RuntimeInfo> {
        let mut runtimes = HashMap::new();
        
        // For now, just check for python.wasm
        let python_wasm = runtime_dir.join("python3/python.wasm");
        if python_wasm.exists() {
            runtimes.insert("python".to_string(), RuntimeInfo {
                name: "python".to_string(),
                wasm_path: python_wasm,
                extensions: vec!["py".to_string()],
                // ...
            });
            info!("🐍 Found Python runtime!");
        }
        
        // Check for ruby.wasm
        let ruby_wasm = runtime_dir.join("ruby3/ruby.wasm");
        if ruby_wasm.exists() {
            runtimes.insert("ruby".to_string(), RuntimeInfo {
                name: "ruby".to_string(), 
                wasm_path: ruby_wasm,
                extensions: vec!["rb".to_string()],
                // ...
            });
            info!("💎 Found Ruby runtime!");
        }
        
        runtimes
    }
}
```

## 🦄 V1B3C0R3 Vision

Imagine dropping ANY language runtime as WASM and having it automatically work with full sandboxing, resource limits, and streaming output! No Docker, no containers, just WASI! 💫

**Let's make Unic0rn the universal code runner!** 🚀