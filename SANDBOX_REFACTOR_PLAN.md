# 🦄 Sandbox Module Refactoring Plan

## 🎯 Goal
Reorganize runner modules to clearly show everything runs in WASI sandbox, with better naming that reflects the architecture!

## 📁 Current Structure (Confusing!)
```rust
runner/
├── mod.rs                    // WasmRunner facade
├── runtimes/                 // <- Confusing name!
│   ├── mod.rs               
│   ├── wasi_native.rs       // Direct WASM execution
│   └── wasi_interpreter.rs  // Python/Ruby/etc on WASI
```

## 🏗️ Proposed Structure (Clear!)
```rust
runner/
├── mod.rs                    // WasmRunner facade
├── sandbox/                  // <- Everything is sandboxed!
│   ├── mod.rs               // Sandbox coordinator
│   ├── wasi_native.rs       // Native WASM components/modules
│   └── wasi_runtime.rs      // Language runtimes (Python/Ruby/etc)
├── runtime_manager.rs        // Runtime discovery & detection
├── process_manager.rs        // Track running apps
└── manifest_extractor.rs    // Extract manifests
```

## 🔄 Refactoring Steps

### Step 1: Rename Module Structure
```bash
# Current -> New
runtimes/ -> sandbox/
wasi_interpreter.rs -> wasi_runtime.rs
```

### Step 2: Update sandbox/mod.rs
```rust
// sandbox/mod.rs
pub mod wasi_native;    // Direct WASM execution
pub mod wasi_runtime;   // Interpreter-based execution

use wasmtime::{Engine, Module};
use std::path::Path;

/// All execution happens in WASI sandbox!
pub enum SandboxExecutor {
    /// Native WASM component/module (Rust, C, Zig compiled to WASM)
    Native(wasi_native::NativeExecutor),
    
    /// Language runtime on WASI (Python, Ruby, Node, etc.)
    Runtime(wasi_runtime::RuntimeExecutor),
}

impl SandboxExecutor {
    pub fn detect(bytes: &[u8], filename: &str) -> ExecutorType {
        // Check if it's native WASM
        if is_wasm_component(bytes) || is_wasm_module(bytes) {
            return ExecutorType::Native;
        }
        
        // Otherwise check file extension for runtime
        match Path::new(filename).extension().and_then(|e| e.to_str()) {
            Some("py") | Some("pyw") => ExecutorType::Runtime("python"),
            Some("rb") | Some("ruby") => ExecutorType::Runtime("ruby"),
            Some("js") | Some("mjs") => ExecutorType::Runtime("node"),
            Some("php") => ExecutorType::Runtime("php"),
            _ => ExecutorType::Unknown
        }
    }
}
```

### Step 3: Update wasi_native.rs
```rust
// sandbox/wasi_native.rs
//! Direct execution of WASM components/modules in sandbox

use wasmtime::*;
use wasmtime_wasi::WasiCtxBuilder;

pub struct NativeExecutor {
    engine: Engine,
}

impl NativeExecutor {
    /// Execute a native WASM component/module directly
    pub async fn execute(
        &self,
        wasm_bytes: &[u8],
        sandbox_dir: &Path,
        args: Vec<String>,
    ) -> Result<Process> {
        // Build WASI context - this is the sandbox!
        let wasi = WasiCtxBuilder::new()
            .args(&args)?
            .preopened_dir(sandbox_dir, "/")?  // Sandbox filesystem
            .inherit_stdio()                    // Allow I/O
            .build()?;
        
        // Run in sandbox
        if is_component(wasm_bytes) {
            self.run_component(wasm_bytes, wasi).await
        } else {
            self.run_module(wasm_bytes, wasi).await
        }
    }
}
```

### Step 4: Update wasi_runtime.rs
```rust
// sandbox/wasi_runtime.rs
//! Execute scripts through language runtimes (all on WASI!)

use wasmtime::*;
use wasmtime_wasi::WasiCtxBuilder;

pub struct RuntimeExecutor {
    runtimes: HashMap<String, Arc<Module>>,  // Precompiled runtimes
    engine: Arc<Engine>,
}

impl RuntimeExecutor {
    /// Load all available language runtimes
    pub fn discover_runtimes(runtime_dir: &Path, engine: Arc<Engine>) -> Self {
        let mut runtimes = HashMap::new();
        
        // Load Python runtime (CPython compiled to WASM)
        if let Ok(bytes) = std::fs::read(runtime_dir.join("python3/python.wasm")) {
            if let Ok(module) = Module::new(&engine, &bytes) {
                runtimes.insert("python".to_string(), Arc::new(module));
                info!("🐍 Loaded Python runtime (WASI)");
            }
        }
        
        // Load Ruby runtime (CRuby compiled to WASM)  
        if let Ok(bytes) = std::fs::read(runtime_dir.join("ruby3/ruby.wasm")) {
            if let Ok(module) = Module::new(&engine, &bytes) {
                runtimes.insert("ruby".to_string(), Arc::new(module));
                info!("💎 Loaded Ruby runtime (WASI)");
            }
        }
        
        // Future: Node, PHP, etc - all on WASI!
        
        Self { runtimes, engine }
    }
    
    /// Execute a script through a language runtime (in WASI sandbox)
    pub async fn execute_script(
        &self,
        runtime: &str,
        script_path: &Path,
        sandbox_dir: &Path,
    ) -> Result<Process> {
        let module = self.runtimes.get(runtime)
            .ok_or("Runtime not found")?;
        
        // Build WASI context - THE SAME SANDBOX AS NATIVE!
        let wasi = WasiCtxBuilder::new()
            .args(&[runtime, script_path.to_str()?])?
            .preopened_dir(sandbox_dir, "/")?  // Same sandbox!
            .env("PYTHONPATH", "./lib")?       // Runtime-specific
            .inherit_stdio()
            .build()?;
        
        // Run the interpreter (which runs the script) in sandbox
        self.run_wasi_module(module, wasi).await
    }
}
```

### Step 5: Update runner/mod.rs imports
```rust
// runner/mod.rs
mod sandbox;           // All execution is sandboxed!
mod runtime_manager;   // Discover & manage runtimes
mod process_manager;   // Track running processes

use sandbox::{SandboxExecutor, ExecutorType};

impl WasmRunner {
    pub async fn run_app(&self, app: App) -> Result<()> {
        // Everything runs in sandbox!
        match SandboxExecutor::detect(&app.bytes, &app.filename) {
            ExecutorType::Native => {
                // Direct WASM execution in sandbox
                sandbox::wasi_native::execute(...).await
            }
            ExecutorType::Runtime(lang) => {
                // Runtime execution in sandbox  
                sandbox::wasi_runtime::execute_script(lang, ...).await
            }
        }
    }
}
```

## 🎯 Benefits of New Structure

1. **Clear Architecture**: `sandbox/` shows everything is sandboxed
2. **Better Names**: 
   - `wasi_native` = direct WASM execution
   - `wasi_runtime` = interpreter-based execution  
3. **Unified Sandbox**: Both paths use same WASI sandbox
4. **Extensible**: Easy to add new runtimes or execution modes
5. **Self-Documenting**: Structure explains the architecture

## 📋 Migration Checklist

- [ ] Create `sandbox/` directory
- [ ] Move `runtimes/wasi_native.rs` → `sandbox/wasi_native.rs`
- [ ] Move `runtimes/wasi_interpreter.rs` → `sandbox/wasi_runtime.rs`
- [ ] Update `sandbox/mod.rs` with new structure
- [ ] Update imports in `runner/mod.rs`
- [ ] Update function names to reflect new structure
- [ ] Add runtime discovery to `wasi_runtime.rs`
- [ ] Test both native and runtime execution paths

## 🔥 Quick Implementation
```bash
# 1. Create new structure
mkdir -p unic0rn_server/src/runner/sandbox
mv unic0rn_server/src/runner/runtimes/* unic0rn_server/src/runner/sandbox/
mv unic0rn_server/src/runner/sandbox/wasi_interpreter.rs \
   unic0rn_server/src/runner/sandbox/wasi_runtime.rs

# 2. Update imports
sed -i 's/mod runtimes/mod sandbox/g' unic0rn_server/src/runner/mod.rs
sed -i 's/runtimes::/sandbox::/g' unic0rn_server/src/runner/*.rs

# 3. Test it!
cargo check
```

## 🦄 Final Vision

```
┌─────────────────────────────────────────────────┐
│                 Unic0rn Server                   │
├─────────────────────────────────────────────────┤
│                  WasmRunner                      │
├─────────────────────────────────────────────────┤
│                WASI Sandbox Layer                │
├──────────────────┬───────────────────────────────┤
│   wasi_native    │      wasi_runtime             │
│  (Direct WASM)   │  (Python/Ruby/Node on WASI)   │
├──────────────────┴───────────────────────────────┤
│            Wasmtime WASI Runtime                 │
└─────────────────────────────────────────────────┘
```

Everything runs in the same secure WASI sandbox! 🔒✨