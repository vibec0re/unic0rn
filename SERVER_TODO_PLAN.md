# 🦄 Unic0rn Server Refactoring Plan

## 🎯 Overview
Complete refactoring of unic0rn_server to improve maintainability, add configuration, and implement proper monitoring.

## 📊 Current State Analysis

### Pain Points
- **websocket.rs**: 966-line monolith with mixed concerns
- **runner.rs**: 1349-line file with duplicated runtime logic  
- **Configuration**: Hardcoded values everywhere
- **Monitoring**: Fake metrics instead of real resource tracking
- **Error Handling**: Inconsistent patterns throughout

## 🚀 Implementation Phases

### Phase 1: Configuration System 🔧
**Priority: HIGH | Timeline: 1-2 days**

#### 1.1 Create Config Module
```rust
unic0rn_server/src/config.rs
/server.example.toml        # Example config file
```

#### 1.2 Config Structure
```toml
[server]
host = "0.0.0.0"
port = 3030
repository_path = "./repository"

[runner]
memory_limit_mb = 100
execution_timeout_seconds = 300
cranelift_optimization = "Speed"
enable_caching = true

runtimes = "./unic0rn_server/runtimes" # default

# No runtime (python) config. Runtimes need to be discovered
# from runtime directory

[[rungroups]]
name = "~SYS"
# no limits

[[rungroups]]
name = "~DISP"
max_proc = 1 # one parallel 

[[rungroups]]
name = "~STAIRS"
max_proc = 1 # one parallel 


[metrics]
enable = true # Enables openmetrics / prometheus exp

```

#### 1.3 Implementation Tasks
- [ ] Create config types with serde
- [ ] Add config validation
- [ ] Support env var overrides (UNIC0RN_SERVER_PORT, etc.)
- [ ] Create example config with documentation
- [ ] Migrate all hardcoded values

---

### Phase 2: WebSocket Handler Decomposition 📡
**Priority: HIGH | Timeline: 2-3 days**

#### 2.1 Module Structure
```rust
websocket/
├── mod.rs                      # Entry point (100 lines max)
├── session.rs                  # WebSocket session state
├── message_router.rs           # Message routing logic
├── handlers/
│   ├── app_lifecycle.rs       # Start/Stop/Restart/Delete
│   ├── file_operations.rs     # Upload/Download/List
│   └── tty.rs                 # TTY attach/detach/input
├── subscription_manager.rs     # Unified subscription handling
└── pollers/
    ├── output.rs              # Output streaming
    └── metrics.rs             # Metrics streaming
```

#### 2.2 Key Refactorings
- [ ] Extract `handle_client_message()` into router + handlers
- [ ] Create `SubscriptionManager` struct for all subscriptions
- [ ] Implement `WebSocketSession` for connection state
- [ ] Extract output polling logic
- [ ] Standardize error responses
- [ ] Add proper cleanup on disconnect

#### 2.3 Function Breakdown Example
```rust
// Before: 966-line handle_client_message()
// After:
async fn handle_client_message(msg: ClientMessage, session: &mut Session) -> Result<()> {
    match msg {
        ClientMessage::StartApp(req) => handlers::start_app(req, session).await,
        ClientMessage::StopApp(req) => handlers::stop_app(req, session).await,
        ClientMessage::Upload(data) => handlers::upload_file(data, session).await,
        // ... etc (20 lines total)
    }
}
```

---

### Phase 3: Runner Refactoring 🏃
**Priority: MEDIUM | Timeline: 2-3 days**

#### 3.1 Architecture Overview 🏗️
**KEY INSIGHT**: Python (and other interpreters) run ON TOP of WASI, not separately!

```
┌─────────────────────────────────────────────────┐
│             Unic0rn Server                       │
├─────────────────────────────────────────────────┤
│                WasmRunner                        │
├─────────────────────────────────────────────────┤
│           Wasmtime WASI Runtime                  │
├──────────────┬──────────────┬──────────────────┤
│  Native WASM │ python.wasm  │   ruby.wasm      │
│   (.wasm)    │  + script.py │   + script.rb    │
├──────────────┴──────────────┴──────────────────┤
│        Sandboxed Filesystem & Resources         │
└─────────────────────────────────────────────────┘
```

- **Native WASM**: Direct execution on WASI runtime
- **Python**: CPython interpreter compiled to WASM (28MB) executes .py scripts  
- **Future**: ruby.wasm, node.wasm, etc. - all running on same WASI sandbox!

All apps get the same security guarantees - filesystem sandboxing, resource limits, etc!

#### 3.2 Module Structure
```rust
runner/
├── mod.rs                  # WasmRunner facade (200 lines)
├── engine.rs              # Wasmtime engine configuration
├── process_manager.rs     # Track running apps & lifecycle
├── runtimes/
│   ├── mod.rs            # Runtime registry & detection
│   ├── wasi_native.rs    # Direct WASI P1/P2 execution
│   └── wasi_interpreter.rs # Python/Ruby/etc on WASI
├── manifest_extractor.rs  # Extract manifests from all app types
└── metrics.rs            # Real resource monitoring
```

#### 3.3 Key Refactorings
- [x] Extract common `StreamWriter` (DONE in Phase 2!)
- [ ] Create `ProcessManager` for tracking running apps
- [ ] Extract manifest extraction logic to dedicated module
- [ ] Move Wasmtime engine config to engine.rs
- [ ] Add runtime discovery from config paths (runtimes/python3/, etc)
- [ ] Implement proper resource cleanup
- [ ] Unify WASI setup for all runtime types

#### 3.4 Runtime Design
```rust
// All runtimes use WASI as the base execution environment!
enum RuntimeType {
    WasiNative,      // Direct .wasm execution
    WasiPython,      // python.wasm interpreter + .py script
    WasiRuby,        // ruby.wasm interpreter + .rb script (future)
    WasiNode,        // node.wasm interpreter + .js script (future)
}

struct RuntimeManager {
    engine: Engine,
    interpreters: HashMap<String, Arc<Module>>, // Precompiled interpreters
}

impl RuntimeManager {
    // Precompile interpreters at startup for fast execution
    async fn load_interpreters(&mut self, runtime_dir: &Path) {
        // Load python.wasm, ruby.wasm, etc.
        // Compile once, use many times!
    }
    
    async fn execute(&self, app_type: RuntimeType, ...) -> Result<()> {
        match app_type {
            WasiNative => self.run_native_wasm(...),
            WasiPython => self.run_interpreter("python", script, ...),
            // All use same WASI sandbox!
        }
    }
}
```

#### 3.5 Benefits of WASI-based Architecture
- **Unified sandboxing**: All languages get same filesystem/network isolation
- **Consistent resource limits**: Memory, CPU, storage limits apply to all
- **Single runtime to maintain**: Just Wasmtime, no Docker/containers needed
- **Fast startup**: Precompiled interpreter modules start instantly
- **Portable**: Interpreters are just WASM files, work anywhere WASI runs

---

### Phase 4: App Options & Autorestart 🔄
**Priority: MEDIUM | Timeline: 1-2 days**

#### 4.1 App Options Structure
```rust
#[derive(Serialize, Deserialize)]
struct AppOptions {
    autorestart: bool,
    restart_policy: RestartPolicy,
    max_restarts: Option<u32>,
    restart_delay_ms: u64,
    environment: HashMap<String, String>,
    memory_limit_override: Option<usize>,
}

enum RestartPolicy {
    Always,
    OnFailure,
    Never,
    ExponentialBackoff { max_delay_ms: u64 },
}
```

#### 4.2 Implementation Tasks
- [ ] Add options to App metadata
- [ ] Implement restart supervisor
- [ ] Add exponential backoff logic
- [ ] Track restart count & history
- [ ] Add restart events to metrics

---

### Phase 5: Metrics & Monitoring 📈
**Priority: LOW | Timeline: 2 days**

#### 5.1 Module Structure
```rust
metrics/
├── mod.rs                 # Metrics coordinator
├── collector.rs          # System metrics collection
├── app_metrics.rs        # Per-app resource tracking
├── export/
│   ├── prometheus.rs     # Prometheus format
│   ├── json.rs          # JSON export
│   └── logs.rs          # Log-based metrics
```

#### 5.2 Metrics to Collect
- [ ] Real memory usage (RSS, heap)
- [ ] CPU usage percentage
- [ ] Wasmtime fuel consumption
- [ ] WebSocket connections count
- [ ] App lifecycle events
- [ ] Restart count & reasons
- [ ] Output bytes streamed
- [ ] Request latencies

#### 5.3 Export Endpoints
```rust
// GET /metrics (Prometheus format)
// GET /metrics/json (JSON format)
// WebSocket: MetricsUpdate messages
```

---

## 📝 Implementation Order

1. **Week 1**: Configuration System + WebSocket Decomposition
2. **Week 2**: Runner Refactoring + App Options
3. **Week 3**: Metrics Implementation + Testing

## 🎯 Success Metrics

- [ ] No file > 300 lines
- [ ] All values configurable
- [ ] Real resource metrics
- [ ] 90% test coverage on new modules
- [ ] Autorestart working with backoff
- [ ] WebSocket port configurable
- [ ] Clean separation of concerns

## 🔥 Quick Wins (Do First!)

1. **Extract StreamWriter** - Easy DRY win
2. **Config for ports** - User-requested feature
3. **Split handle_client_message** - Biggest readability win
4. **Real memory metrics** - Replace fake data

## 📚 Dependencies to Add

```toml
[dependencies]
sysinfo = "0.30"          # Real system metrics
config = "0.13"           # Config management
prometheus = "0.13"       # Metrics export
```

## 🦄 V1B3C0R3 N0T3S

- Keep the emoji game strong! 💫
- Maintain backward compatibility
- Add feature flags for experimental stuff
- Document everything with examples
- Make it FAST and CLEAN!

---

**LET'S FUCKING GOOOOO!** 🚀🦄✨
