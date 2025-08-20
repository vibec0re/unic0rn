# 🖥️ TTY Interactive Terminal Plan for Unic0rn WebRunner

## 🎯 Vision
Add interactive TTY/terminal capabilities to the Unic0rn WebUI, enabling users to interact with WASI and Python apps in real-time through a web-based terminal interface.

## 🏗️ Architecture Overview

### Current State
- ✅ Unidirectional output (stdout/stderr) → WebSocket → WebUI display
- ✅ WASI apps with MemoryOutputPipe for output capture
- ✅ Python apps via Python WASI runtime
- ⚫ No interactive stdin support
- ⚫ No terminal emulation in WebUI

### Target Architecture

```
[WASI/Python App] ←→ [Custom Pipe] ←→ [WasmRunner] ←→ [WebSocket] ←→ [WebUI xterm.js]
     stdin/stdout      bidirectional     message      TTY protocol    interactive
                       pipe bridge       routing                      terminal
```

## 🔧 Technical Components

### 1. Frontend: xterm.js Integration

**Library**: xterm.js v5.x (maintained, WebAssembly-ready)

**Features**:
- Full VT100/VT220 terminal emulation
- Real-time character-by-character input
- ANSI escape sequence support for colors/cursor control
- Resize handling for terminal dimensions
- Copy/paste support
- Addon ecosystem (fit, search, etc.)

**Implementation**:
```rust
// In unic0rn_web/src/main.rs - new Terminal component
struct TerminalComponent {
    terminal: Option<Terminal>,    // xterm.js instance
    websocket: Option<WebSocket>,  // TTY WebSocket connection
    app_uuid: Uuid,               // Connected app
}

// WebSocket TTY protocol extension
enum TTYMessage {
    Input { data: Vec<u8> },           // Keystrokes/input to app
    Output { data: Vec<u8> },          // Output from app
    Resize { cols: u16, rows: u16 },   // Terminal resize
    AttachTTY { uuid: Uuid },          // Connect terminal to app
    DetachTTY { uuid: Uuid },          // Disconnect terminal
}
```

### 2. Backend: Custom Stdin/Stdout Pipes

**Challenge**: Wasmtime's `MemoryOutputPipe` is write-only. Need bidirectional pipe.

**Solution**: Custom `InteractivePipe` implementation

```rust
// New bidirectional pipe for interactive I/O
pub struct InteractivePipe {
    input_buffer: Arc<Mutex<VecDeque<u8>>>,     // Buffered stdin
    output_sender: mpsc::UnboundedSender<Vec<u8>>, // Live stdout
    input_waiter: Arc<Notify>,                   // Wake on input available
}

impl InteractivePipe {
    // Send input from WebUI to WASI app
    pub fn send_input(&self, data: &[u8]) {
        let mut buffer = self.input_buffer.lock();
        buffer.extend(data);
        self.input_waiter.notify_one(); // Wake waiting read()
    }
    
    // Non-blocking read for WASI stdin
    pub fn try_read(&self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut input = self.input_buffer.lock();
        if input.is_empty() {
            return Err(std::io::ErrorKind::WouldBlock.into());
        }
        // Copy available bytes to buf
    }
    
    // Blocking read with timeout for WASI stdin
    pub async fn read_with_timeout(&self, buf: &mut [u8]) -> std::io::Result<usize> {
        // Wait for input or timeout
    }
}

// Implement std::io::Read and Write traits
impl std::io::Read for InteractivePipe { /* ... */ }
impl std::io::Write for InteractivePipe { /* ... */ }
```

### 3. WebSocket Protocol Extension

**Current Messages**: `ClientMessage` and `ServerMessage` enums

**New TTY Messages**:
```rust
// Extend ClientMessage
enum ClientMessage {
    // ... existing messages
    AttachTTY { uuid: Uuid },
    DetachTTY { uuid: Uuid },
    TTYInput { uuid: Uuid, data: Vec<u8> },
    TTYResize { uuid: Uuid, cols: u16, rows: u16 },
}

// Extend ServerMessage  
enum ServerMessage {
    // ... existing messages
    TTYAttached { uuid: Uuid },
    TTYDetached { uuid: Uuid },
    TTYOutput { uuid: Uuid, data: Vec<u8> },
    TTYError { uuid: Uuid, message: String },
}
```

### 4. Runner Integration

**Modify `WasmRunner`**:
```rust
impl WasmRunner {
    // New method for interactive app startup
    pub async fn start_interactive_app(
        &self,
        uuid: Uuid,
        wasm: Vec<u8>,
        storage_dir: PathBuf,
        tty_sender: mpsc::UnboundedSender<(Uuid, Vec<u8>)>, // TTY output channel
    ) -> Result<(u32, InteractivePipe), AppError> {
        
        // Create bidirectional pipe
        let interactive_pipe = InteractivePipe::new(tty_sender, uuid);
        
        // Configure WASI with interactive stdio
        let wasi = WasiCtxBuilder::new()
            .stdin(interactive_pipe.clone())     // Interactive stdin
            .stdout(interactive_pipe.clone())    // Live stdout  
            .stderr(interactive_pipe.clone())    // Live stderr
            .preopened_dir(&storage_dir, "/")?
            .build();
            
        // Rest similar to current start_app...
    }
    
    // Send input to specific app
    pub fn send_tty_input(&self, uuid: Uuid, data: &[u8]) -> Result<(), AppError> {
        if let Some(app) = self.running_apps.get(&uuid) {
            app.interactive_pipe.send_input(data)?;
        }
        Ok(())
    }
}
```

## 🐍 Python Integration

**Python TTY Support**:
- Python WASI runtime already supports stdin/stdout
- base.py modification for interactive mode:

```python
# In base.py - handle interactive mode
if stage == 'run':
    # Set up interactive mode
    import sys
    sys.stdin = sys.__stdin__  # Use real stdin
    sys.stdout = sys.__stdout__  # Use real stdout
    
    # Import and run user script interactively
    exec(code, namespace)
```

## 🚀 Implementation Phases

### Phase 1: Bidirectional Pipes
- ✅ Create `InteractivePipe` struct
- ✅ Implement `Read`/`Write` traits
- ✅ Add async input buffering with `tokio::sync::Notify`
- ✅ Test with simple WASI echo program

### Phase 2: WebSocket TTY Protocol  
- ✅ Extend `ClientMessage`/`ServerMessage` enums
- ✅ Add TTY message handlers in `websocket.rs`
- ✅ Route TTY input/output between WebSocket and Runner
- ✅ Handle TTY attach/detach lifecycle

### Phase 3: Frontend Terminal
- ✅ Add xterm.js dependency to `unic0rn_web`
- ✅ Create `TerminalComponent` in WebUI
- ✅ Connect xterm.js to TTY WebSocket messages
- ✅ Handle terminal resize, input, output
- ✅ Add terminal UI controls (attach/detach buttons)

### Phase 4: WASI Integration
- ✅ Modify `start_app` to use `InteractivePipe` when TTY requested
- ✅ Handle both interactive and non-interactive modes
- ✅ Ensure backward compatibility with current output-only apps

### Phase 5: Python TTY Support
- ✅ Modify base.py for interactive Python execution  
- ✅ Test Python interactive apps (input/output loops)
- ✅ Handle Python-specific TTY edge cases

### Phase 6: Advanced Features
- 🔄 Terminal history/scrollback
- 🔄 Multiple terminal tabs per app
- 🔄 Terminal themes and customization
- 🔄 File upload/download via terminal

## 🔍 Research Findings

### xterm.js Ecosystem
- **Core**: Full terminal emulation with excellent WebAssembly integration examples
- **Addons**: fit (auto-resize), search, webgl-renderer for performance
- **WASI Examples**: Wasmer docs show xterm.js + WASI integration patterns
- **wasm-webterm**: Existing xterm.js addon for WASM binaries with WASI support

### Wasmtime WASI stdin Support
- **Built-in**: `wasmtime_wasi::stdin()` function for host stdin
- **Custom**: `WasiCtxBuilder::stdin()` accepts custom `Read` implementations  
- **Async**: Full async support with tokio integration
- **Limitations**: No WebSocket/network support in WASI yet (wasi-sockets proposal pending)

### Known Challenges
1. **Buffer Management**: Balancing input buffering vs responsiveness
2. **Character Encoding**: UTF-8 handling for international characters
3. **Terminal State**: Maintaining cursor position, colors across WebSocket
4. **Performance**: Minimizing latency for real-time typing experience
5. **Error Handling**: Graceful handling of app crashes during TTY session

## 🎛️ Configuration Options

```toml
# New fields in app metadata
[runtime]
interactive_tty = true          # Enable TTY mode for this app
terminal_cols = 80              # Default terminal width
terminal_rows = 24              # Default terminal height  
input_timeout_ms = 5000         # Stdin read timeout
output_buffer_size = 8192       # Output buffer size
```

## 🔒 Security Considerations

- **Input Sanitization**: Validate TTY input to prevent injection attacks
- **Resource Limits**: Prevent TTY apps from consuming excessive resources
- **Access Control**: Only authenticated users can attach to TTY sessions
- **Session Isolation**: Each TTY session isolated per user/app

## 🧪 Testing Strategy

1. **Unit Tests**: InteractivePipe read/write operations
2. **Integration Tests**: WebSocket TTY protocol messages  
3. **E2E Tests**: Full terminal interaction through WebUI
4. **Performance Tests**: Input latency and output throughput
5. **Compatibility**: Test with various WASI and Python programs

## 🎉 Expected Benefits

- **🚀 Enhanced Interactivity**: Real-time app interaction
- **🔧 Better Debugging**: Live debugging of running apps
- **📊 Improved UX**: Familiar terminal interface for developers
- **🐍 Python REPL**: Interactive Python development environment
- **🎯 Feature Parity**: Match native terminal application capabilities

## 🦄 V1B3C0R3 INTEGRATION

This TTY feature aligns perfectly with Unic0rn's vision of browser-based WebAssembly execution with full platform capabilities. Users will experience native-like terminal interaction directly in their browser! 

**Next Steps**: Start with Phase 1 (InteractivePipe) and incrementally build toward full TTY support! 🚀✨