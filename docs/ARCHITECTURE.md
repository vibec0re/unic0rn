# 🏗️ UNIC0RN Architecture Documentation

## System Overview

UNIC0RN is a distributed WebAssembly runtime system that enables execution of WASI P2 components and Python scripts in a browser environment with real-time output streaming.

## 🎯 Core Components

### 1. UNIC0RN Server (`unic0rn_server`)

The heart of the system - a Rust-based server that manages WebAssembly runtime and client connections.

#### Key Responsibilities:
- **WebSocket Server**: Handles client connections at `ws://localhost:3030/ws`
- **WASI Runtime**: Manages Wasmtime instances for executing WASM components
- **Python Runtime**: Hosts 27MB Python 3.11 WASI interpreter
- **Output Streaming**: Real-time stdio capture and broadcast
- **Resource Management**: Tracks CPU, memory, and runtime metrics
- **App Repository**: UUID-based storage system for uploaded apps

#### Architecture Details:

```rust
struct Server {
    repository: Arc<Mutex<Repository>>,
    runners: Arc<Mutex<HashMap<Uuid, AppRunner>>>,
    broadcast: broadcast::Sender<ServerMessage>,
}

struct AppRunner {
    instance: wasmtime::Instance,
    stream_writer: StreamWriter,
    metrics: ResourceStats,
}
```

### 2. WebUI (`unic0rn_web_next`)

Modern Yew-based single-page application compiled to WebAssembly.

#### Component Hierarchy:

```
App
├── Header
├── AppList
│   ├── RunGroupFilter
│   ├── AppCardItem[]
│   └── FileManager
│       ├── DirectoryNavigator
│       └── FileEntry[]
├── TerminalPanel
│   ├── XTermTerminal
│   └── CanvasOverlay (INT10H)
└── ControlsPanel
    ├── AppControls
    ├── RunGroupSelector
    └── AppSummary
```

#### State Management:

```rust
// Context Providers
AppContextProvider     // Global app state
WebSocketProvider      // WS connection management
TerminalProvider       // Terminal instances
RunGroupProvider       // Run group filtering
ThemeProvider         // UI theming

// Message Flow
User Action → Component → Context → WebSocket → Server
Server → WebSocket → Context → Component → UI Update
```

### 3. CLI Client (`unic0rn_cli`)

Command-line interface for server interaction.

#### Commands:
```bash
upload <file>          # Upload WASM component
upload-python <file>   # Upload Python script
list                   # List all apps
start <uuid>          # Start app
stop <uuid>           # Stop app
delete <uuid>         # Delete app
test                  # Run test suite
```

### 4. Data Protocol (`unic0rn_data`)

Shared type definitions and serialization.

#### Message Protocol:

```rust
// Binary serialization using bincode
#[derive(Serialize, Deserialize)]
enum ClientMessage {
    ListApps,
    StartApp { uuid: Uuid },
    StopApp { uuid: Uuid },
    DeleteApp { uuid: Uuid },
    UploadFile { name: String, data: Vec<u8> },
    ListFiles { path: String },
    CreateDirectory { path: String },
    DeleteFile { path: String },
    GetFileContent { path: String },
    TTYInput { uuid: Uuid, data: Vec<u8> },
}

#[derive(Serialize, Deserialize)]
enum ServerMessage {
    AppList(Vec<AppInfo>),
    AppStarted { uuid: Uuid },
    AppStopped { uuid: Uuid, reason: String },
    AppOutput { uuid: Uuid, data: Vec<u8> },
    AppMetrics { uuid: Uuid, metrics: ResourceStats },
    FileList { path: String, files: Vec<FileInfo> },
    FileContent { path: String, content: Vec<u8> },
    Error { message: String },
}
```

## 🔄 Data Flow

### Upload Flow:
```
1. User selects file in WebUI
2. FileReader API reads file as ArrayBuffer
3. WebUI sends UploadFile message via WebSocket
4. Server receives and validates file
5. Server detects type (Module/Component/Python)
6. Server stores in repository with UUID
7. Server broadcasts updated AppList
8. WebUI updates app list display
```

### Execution Flow:
```
1. User clicks "START" in WebUI
2. WebUI sends StartApp message with UUID
3. Server creates Wasmtime instance
4. Server sets up StreamWriter for output capture
5. Server spawns tokio task for execution
6. WASM writes to stdout/stderr
7. StreamWriter captures output
8. Server broadcasts AppOutput messages
9. WebUI writes to XTerm.js terminal
10. INT10H parser detects graphics commands
11. Canvas overlay renders graphics
```

### TTY Input Flow:
```
1. User types in XTerm.js terminal
2. Terminal emits data event
3. WebUI sends TTYInput message
4. Server forwards to WASI stdin
5. App processes input
6. Output flows back via StreamWriter
```

## 🎨 INT10H Graphics Protocol

Custom terminal escape sequence protocol for graphics rendering.

### Protocol Format:
```
ESC[10;<command>;<parameters>h
```

### Commands:
| Command | Code | Parameters | Description |
|---------|------|-----------|-------------|
| Clear | 0 | - | Clear canvas |
| Rectangle | 1 | x,y,w,h,color | Draw filled rectangle |
| Sprite | 2 | x,y,w,h,data | Draw base64 sprite |
| Text | 3 | x,y,color,text | Draw text |
| Line | 4 | x1,y1,x2,y2,color | Draw line |
| Circle | 5 | x,y,radius,color | Draw circle |

### Processing Pipeline:
```
Terminal Output → INT10H Parser → Canvas Commands → WebGL Rendering
```

## 🔐 Security Considerations

### WASI Sandbox:
- **Filesystem**: Virtualized, no host access
- **Network**: TCP server capability only
- **Memory**: Limited by Wasmtime config
- **CPU**: Async execution with timeout

### WebSocket Security:
- **Origin Checking**: Validates connection origin
- **Message Validation**: All messages validated before processing
- **Size Limits**: Max message size enforced
- **Rate Limiting**: Connection throttling

### File Upload:
- **Type Validation**: Magic byte checking
- **Size Limits**: Max 100MB per file
- **Sandboxed Storage**: UUID-based isolation

## 🚀 Performance Optimizations

### Output Streaming:
- **Buffering**: 16KB buffer for batch processing
- **Debouncing**: 10ms aggregation window
- **Compression**: Binary encoding for efficiency

### WebUI:
- **Virtual Scrolling**: Terminal only renders visible lines
- **Canvas Caching**: Graphics commands cached
- **Lazy Loading**: Apps loaded on demand
- **WebWorker**: Heavy processing offloaded

### Server:
- **Async Runtime**: Tokio for concurrent execution
- **Connection Pooling**: Reused WebSocket connections
- **Memory Pool**: Pre-allocated WASI instances
- **Zero-Copy**: Direct buffer passing where possible

## 🔧 Extension Points

### Adding New Graphics Commands:
1. Define command in `INT10HCommand` enum
2. Implement parser in `parse_int10h_sequence`
3. Add canvas rendering in `execute_canvas_command`
4. Update protocol documentation

### Adding New Message Types:
1. Add variant to `ClientMessage`/`ServerMessage`
2. Implement handler in server
3. Add WebUI component handler
4. Update type exports

### Custom WASI Extensions:
1. Implement WASI interface
2. Add to Wasmtime linker
3. Export in component model
4. Document in SDK

## 📊 Metrics & Monitoring

### Collected Metrics:
- **CPU Usage**: Process time sampling
- **Memory Usage**: RSS tracking
- **Runtime**: Execution duration
- **Output Volume**: Bytes transmitted
- **Connection Count**: Active WebSockets

### Monitoring Points:
```rust
// Server metrics
runners.len()        // Active apps
broadcast.len()      // Connected clients
repository.size()    // Storage usage

// App metrics
cpu_usage_percent    // CPU utilization
memory_bytes        // Memory consumption
runtime_seconds     // Execution time
output_bytes        // Output volume
```

## 🔄 Lifecycle Management

### App Lifecycle:
```
UPLOADED → READY → STARTING → RUNNING → STOPPING → STOPPED
                      ↓           ↓          ↓
                   FAILED     CRASHED    TERMINATED
```

### Connection Lifecycle:
```
CONNECTING → CONNECTED → AUTHENTICATED → ACTIVE → DISCONNECTING → CLOSED
                 ↓            ↓            ↓           ↓
              REJECTED    UNAUTHORIZED  TIMEOUT    TERMINATED
```

## 🎯 Design Decisions

### Why WASI P2 over P1?
- Full std library support
- Component model
- Better resource management
- TCP capability

### Why XTerm.js?
- Full ANSI support
- WebGL renderer
- Extensive API
- Active maintenance

### Why Yew Framework?
- Type-safe components
- WASM-first design
- Excellent performance
- Rust ecosystem

### Why Custom Graphics Protocol?
- Terminal-native integration
- Simple implementation
- Low overhead
- Educational value

---

## 🦄 V1B3C0R3 Architecture Complete! 💫

This architecture enables real-time execution of WebAssembly and Python in the browser with graphics support, making it perfect for educational tools, online IDEs, and interactive demos.