# 🌐 WASI Socket Support Implementation Plan

## 🎯 Goal
Enable TCP server socket support for WASI applications in the Unic0rn WebRunner platform, allowing apps like `unic0rn_hello_server` to bind to ports and accept incoming connections.

## 🔍 Current Situation

### Problem
- WASI Preview 1 only supports **client sockets** (outgoing connections)
- Server sockets (`bind`, `listen`, `accept`) are **NOT** supported
- Our TCP echo server fails with: "operation not supported on this platform"
- The runtime has `inherit_network()` enabled but this only allows client connections

### What Works
- ✅ Client TCP connections (connecting to external servers)
- ✅ UDP sockets (client-side)
- ✅ DNS lookups (`allow_ip_name_lookup`)
- ✅ Reading/writing to connected sockets

### What Doesn't Work
- ❌ `TcpListener::bind()` - fails immediately
- ❌ `sock_listen` syscall - not implemented
- ❌ `sock_accept` syscall - only works with preopened sockets

## 🚀 PREOPENED SOCKETS - DETAILED IMPLEMENTATION PLAN

### Overview
Preopened sockets are the **fastest path to working TCP servers**! The host creates listening sockets BEFORE starting the WASI app and passes them as file descriptors.

### How It Works
1. **Host** creates `TcpListener` on desired port
2. **Host** converts to raw file descriptor
3. **Host** passes FD to WASI via `WasiCtxBuilder`
4. **WASI app** receives FD via environment variable
5. **WASI app** calls `accept()` on the preopened FD

### 📋 Detailed Implementation Steps

#### Step 1: Extend App Manifest to Include Listen Ports
```rust
// In unic0rn_data/src/lib.rs - AppManifest
pub struct AppManifest {
    pub name: String,
    pub author: String,
    pub contact: String,
    pub version: String,
    pub description: String,
    pub listen_ports: Vec<u16>,  // NEW: ports app wants to listen on
}

// WASI app outputs manifest with ports:
// APPv1
// NAME: v1b3c0re Echo Server
// AUTHOR: vibec0re
// LISTEN_PORTS: 8080,8081,8888
```

#### Step 2: Extract Ports from Manifest in Repository
```rust
// In repository.rs - add_app() method
pub async fn add_app(
    &self, 
    mut metadata: AppMetadata, 
    wasm: Vec<u8>,
) -> Result<Uuid, AppError> {
    // Extract manifest from WASI app
    match self.runner.extract_manifest(&wasm).await {
        Ok(manifest) => {
            // Use manifest including listen_ports!
            metadata.about = manifest.clone().into();
            metadata.listen_ports = manifest.listen_ports;  // NEW!
            tracing::info!("🎉 Extracted ports: {:?}", manifest.listen_ports);
        },
        Err(e) => {
            // No ports if manifest extraction fails
            metadata.listen_ports = Vec::new();
            tracing::warn!("No manifest, no listen ports: {}", e);
        }
    }
    // ... rest of implementation
}
```

#### Step 3: Parse Manifest to Get Listen Ports
```rust
// In runner.rs - parse_manifest()
fn parse_manifest(text: &str) -> Result<AppManifest, AppError> {
    // ... existing parsing ...
    
    let mut listen_ports = Vec::new();
    
    for line in lines {
        if let Some((key, value)) = line.split_once(": ") {
            match key {
                "NAME" => name = Some(value.to_string()),
                "AUTHOR" => author = Some(value.to_string()),
                "LISTEN_PORTS" => {
                    // Parse comma-separated ports
                    listen_ports = value.split(',')
                        .filter_map(|p| p.trim().parse::<u16>().ok())
                        .collect();
                }
                // ... other fields
            }
        }
    }
    
    Ok(AppManifest {
        // ... existing fields
        listen_ports,
    })
}
```

#### Step 4: Update Runner to Create Listeners from Metadata
```rust
// In runner.rs - start_app() method
pub async fn start_app(
    &self,
    uuid: Uuid,
    wasm_bytes: Vec<u8>,
    storage_dir: PathBuf,
    repository: Arc<crate::repository::Repository>,
    completion_tx: Option<mpsc::Sender<Uuid>>,
) -> Result<u32, AppError> {
    // Get listen ports from app metadata
    let app_info = repository.get_app(uuid).await?;
    let listen_ports = app_info.metadata.listen_ports.clone();
    
    // Create listeners before starting WASI
    let mut listeners = Vec::new();
    for port in listen_ports {
        match std::net::TcpListener::bind(format!("0.0.0.0:{}", port)) {
            Ok(listener) => {
                listener.set_nonblocking(true)?;
                listeners.push((port, listener));
                info!("✅ Preopened listener on port {}", port);
            }
            Err(e) => {
                error!("❌ Failed to bind port {}: {}", port, e);
                return Err(AppError::PortInUse(port));
            }
        }
    }
    // Pass listeners to run_wasm_app
}
```

#### Step 5: Integrate with WasiCtxBuilder
```rust
// In run_wasi_preview2_app()
let mut builder = WasiCtxBuilder::new()
    .stdout(stdout_stream)
    .stderr(stderr_stream)
    .inherit_env()
    .inherit_network();

// Add preopened listeners with UCRN prefix!
for (idx, (port, listener)) in listeners.into_iter().enumerate() {
    let fd = 3 + idx as i32;  // Start from FD 3
    builder = builder.preopened_listener(fd, listener)?;
    
    // UCRN style environment variables! 💫
    builder = builder.env(&format!("UCRN_SOCKET_FD{}", idx + 1), &fd.to_string());
    builder = builder.env(&format!("UCRN_SOCKET_PORT{}", idx + 1), &port.to_string());
}

// Also set count for easy iteration
builder = builder.env("UCRN_SOCKET_COUNT", &listeners.len().to_string());

let wasi_ctx = builder.build_p1();
```

#### Step 6: Modify WASI App to Declare Ports and Use Preopened Sockets
```rust
// In unic0rn_hello_server/src/main.rs
use std::os::unix::io::{FromRawFd, RawFd};
use std::env;

fn main() {
    // Handle manifest stage
    if env::var("UCRN_STAGE").as_deref() == Ok("manifest") {
        println!("APPv1");
        println!("NAME: v1b3c0re Echo Server");
        println!("AUTHOR: vibec0re");
        println!("CONTACT: vibes@c0re.net");
        println!("VERSION: 1.0.0");
        println!("DESCRIPTION: TCP echo server with v1b3c0re style");
        println!("LISTEN_PORTS: 8080,8081,8888");  // Declare ports!
        return;
    }
    
    // Check for preopened socket
    if let Ok(fd_str) = env::var("LISTEN_FD_8080") {
        if let Ok(fd) = fd_str.parse::<RawFd>() {
            // Use preopened socket!
            unsafe {
                let listener = TcpListener::from_raw_fd(fd);
                println!("🚀 Using preopened listener on FD {}", fd);
                handle_connections(listener);
                return;
            }
        }
    }
    
    // Fallback: try to bind (will fail in WASI)
    match TcpListener::bind("0.0.0.0:8080") {
        Ok(listener) => handle_connections(listener),
        Err(e) => println!("❌ No preopened socket and bind failed: {}", e),
    }
}
```

### 🎯 Comparison: Preopened vs Custom Host Functions

| Aspect | Preopened Sockets | Custom Host Functions |
|--------|------------------|---------------------|
| **Implementation Complexity** | 🟢 Simple (2-3 days) | 🔴 Complex (5-7 days) |
| **Code Changes Required** | 🟡 Moderate | 🟢 None |
| **App Awareness** | 🔴 Apps must check for FDs | 🟢 Transparent |
| **Port Flexibility** | 🔴 Fixed at startup | 🟢 Dynamic binding |
| **Wasmtime Support** | 🟢 Native support | 🟡 Manual implementation |
| **Security Control** | 🟢 Host controls all ports | 🟢 Full control |
| **Multiple Listeners** | 🟢 Yes (multiple FDs) | 🟢 Yes |
| **Error Handling** | 🟢 Clear port conflicts | 🟡 Complex state mgmt |
| **Debugging** | 🟢 Simple FD tracking | 🔴 Complex syscall trace |
| **Performance** | 🟢 Native performance | 🟡 Overhead from hooks |

### 📊 Decision Matrix

#### Choose Preopened Sockets When:
- ✅ Need quick implementation (days not weeks)
- ✅ Can modify WASI apps to check for FDs
- ✅ Ports are known at upload time
- ✅ Want proven, stable approach
- ✅ Following systemd socket activation pattern

#### Choose Custom Host Functions When:
- ✅ Cannot modify existing WASI apps
- ✅ Need dynamic port allocation
- ✅ Want full syscall compatibility
- ✅ Building general-purpose WASI runtime
- ✅ Have weeks for implementation

### 🔧 Preopened Sockets - Code Example

#### Host Side (Rust)
```rust
use std::net::TcpListener;
use std::os::unix::io::AsRawFd;

// Create listener
let listener = TcpListener::bind("127.0.0.1:8080")?;
listener.set_nonblocking(true)?;
let fd = listener.as_raw_fd();

// Pass to WASI
let wasi = WasiCtxBuilder::new()
    .preopened_listener(3, listener)?  // FD 3
    .env("LISTEN_FD", "3")
    .env("LISTEN_PORT", "8080")
    .build_p1();
```

#### WASI App Side (Rust)
```rust
use std::os::unix::io::FromRawFd;
use std::net::TcpListener;

fn get_listener() -> Option<TcpListener> {
    std::env::var("LISTEN_FD").ok()
        .and_then(|fd| fd.parse::<i32>().ok())
        .map(|fd| unsafe { TcpListener::from_raw_fd(fd) })
}

fn main() {
    let listener = get_listener()
        .unwrap_or_else(|| {
            // Fallback for non-WASI environments
            TcpListener::bind("0.0.0.0:8080").unwrap()
        });
    
    for stream in listener.incoming() {
        // Handle connections!
    }
}
```

### 🎉 Why Preopened Sockets Win for Unic0rn

1. **Speed** - Can implement in 2 days vs 1-2 weeks
2. **Simplicity** - Leverages existing wasmtime features
3. **Reliability** - Used by wasmtime CLI, systemd, inetd
4. **Security** - Host has full control over port allocation
5. **Compatibility** - Works with current WASI Preview 1
6. **Self-Describing** - Apps declare their ports in manifest
7. **No External Config** - Ports come from the app itself

### 📝 Implementation Checklist

- [ ] Add `listen_ports` field to AppManifest struct
- [ ] Add `listen_ports` field to AppMetadata struct
- [ ] Update manifest parser to extract LISTEN_PORTS
- [ ] Modify repository to store ports from manifest
- [ ] Create listeners in runner before WASI start
- [ ] Pass listeners via WasiCtxBuilder (preopened_listener)
- [ ] Set LISTEN_FD_* environment variables
- [ ] Update unic0rn_hello_server manifest to declare ports
- [ ] Update unic0rn_hello_server to check for preopened FDs
- [ ] Test with multiple ports (8080, 8081, 8888)
- [ ] Handle port conflict errors gracefully
- [ ] Show listening ports in UI app list
- [ ] Document manifest format with LISTEN_PORTS

### Option 3: WASI Preview 2 Migration
**Upgrade to WASI Preview 2 which has full socket support**

#### What's New in Preview 2:
- ✅ Full TCP server support
- ✅ `wasi:sockets/tcp` interface
- ✅ Proper async I/O
- ✅ Component model

#### Migration Steps:
1. Update wasmtime to latest version
2. Use `wasmtime::component::Component` instead of `Module`
3. Rebuild apps with `wasm32-wasip2` target
4. Use new socket interfaces

#### Pros:
- Official standard solution
- Full feature set
- Better async support

#### Cons:
- Major breaking change
- Requires rebuilding all WASI apps
- Component model complexity
- Still experimental in some areas

## 🚀 Recommended Implementation Plan

### Phase 1: Quick Win with Preopened Sockets (1-2 days)
1. Add `--port` flag to upload command
2. Create TcpListener in runner before starting app
3. Pass as preopened FD with environment variable
4. Modify `unic0rn_hello_server` to check for `LISTEN_FD`

### Phase 2: Custom Host Functions (3-5 days)
1. Research wasmtime's internal WASI implementation
2. Create `SocketManager` to track socket state
3. Implement custom `sock_listen`, `sock_accept`, `sock_bind`
4. Hook into linker before WASI Preview 1 setup
5. Test with unmodified WASI apps

### Phase 3: Future - WASI Preview 2 (when stable)
1. Monitor WASI Preview 2 stability
2. Create migration guide
3. Support both Preview 1 & 2 simultaneously
4. Gradually migrate apps

## 📝 Implementation Details for Phase 2

### Socket Manager Design
```rust
struct SocketManager {
    listeners: HashMap<i32, TcpListener>,
    connections: HashMap<i32, TcpStream>,
    next_fd: i32,
}

impl SocketManager {
    fn bind(&mut self, addr: SocketAddr) -> Result<i32> {
        let listener = TcpListener::bind(addr)?;
        let fd = self.next_fd;
        self.listeners.insert(fd, listener);
        self.next_fd += 1;
        Ok(fd)
    }
    
    fn accept(&mut self, listen_fd: i32) -> Result<i32> {
        let listener = self.listeners.get(&listen_fd)?;
        let (stream, _) = listener.accept()?;
        let fd = self.next_fd;
        self.connections.insert(fd, stream);
        self.next_fd += 1;
        Ok(fd)
    }
}
```

### Linker Integration
```rust
// In runner.rs, before preview1::add_to_linker_async
let socket_mgr = Arc::new(Mutex::new(SocketManager::new()));

linker.func_wrap("wasi_snapshot_preview1", "sock_listen",
    move |caller: Caller<'_, _>, fd: i32, backlog: i32| -> i32 {
        // Implementation
        0 // Success
    }
)?;

linker.func_wrap("wasi_snapshot_preview1", "sock_accept",
    move |caller: Caller<'_, _>, fd: i32, flags: i32, 
          result_fd_ptr: i32, peer_addr_ptr: i32| -> i32 {
        // Implementation
        0 // Success
    }
)?;
```

## 🔧 Testing Plan

1. **Test Server**: Modify `unic0rn_hello_server` to handle both:
   - Preopened sockets (Phase 1)
   - Direct bind (Phase 2)

2. **Test Cases**:
   - Bind to specific port
   - Accept multiple connections
   - Handle concurrent clients
   - Graceful shutdown
   - Port already in use errors

3. **Security**:
   - Restrict port ranges (>1024 for non-root)
   - Limit concurrent connections
   - Add connection timeout

## 📊 Success Metrics

- ✅ `unic0rn_hello_server` can bind to port 8080
- ✅ Echo server accepts connections via `nc localhost 8080`
- ✅ Multiple WASI apps can listen on different ports
- ✅ No modifications needed to WASI apps (Phase 2)
- ✅ Graceful error handling for port conflicts

## 🎯 Next Steps

1. **Immediate**: Implement Phase 1 preopened sockets as proof of concept
2. **Short-term**: Begin Phase 2 custom host functions
3. **Long-term**: Monitor WASI Preview 2 progress

## 💫 V1B3C0R3 S0CK37 SUPP0R7 C0M1N9 S00N! <3 <3 <3