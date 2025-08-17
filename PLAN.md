# 🚀 WebRunner - WASM Application Platform

## 🎯 Project Overview
A real-time web platform for running WebAssembly applications with a Rust-based UI and streaming capabilities.

## 🏗️ Architecture

### Core Components

#### 1. **unic0rn_data** - Shared Data Structures
- Common types and structs used across all crates
- CBOR serialization/deserialization
- Message protocol definitions
- Repository metadata structures

#### 2. **unic0rn_web** - Yew Web UI
- Repository browser interface
- Real-time terminal output display
- WASM app management controls (start/stop/restart)
- WebSocket connection to server
- Live stdio streaming viewer

#### 3. **unic0rn_server** - API Server & Runtime
- WASM runtime using wasmtime/wasmer
- WebSocket API (CBOR-only protocol)
- Repository management
- Process lifecycle management
- Real-time stdio streaming

#### 4. **unic0rn_hello** - Example WASM App
- Hello world demonstration
- API usage examples
- Template for new apps

## 📦 Repository Structure

```
Repository/
├── {uuid}/
│   ├── app.wasm         # Compiled WASM binary
│   └── app.meta.toml    # Application metadata
```

## 🔌 API Specification

### WebSocket API (CBOR Protocol)

#### Server → Client Messages
```rust
enum ServerMessage {
    AppList(Vec<AppMetadata>),
    AppStarted { uuid: Uuid, pid: u32 },
    AppStopped { uuid: Uuid },
    StdioOutput { uuid: Uuid, data: Vec<u8> },
    Error { code: u32, message: String },
}
```

#### Client → Server Messages
```rust
enum ClientMessage {
    ListApps,
    StartApp { uuid: Uuid },
    StopApp { uuid: Uuid },
    AddApp { meta: Metadata, wasm: Vec<u8> },
    UpdateApp { uuid: Uuid, wasm: Vec<u8> },
    SetMetadata { uuid: Uuid, meta: Metadata },
}
```

### WASM App API
```rust
// Entry point
fn main(meta: Meta, display: Display) {
    display.send("Hello from WASM!");
}
```

## 🛠️ Implementation Phases

### Phase 1: Foundation (Week 1-2)
- [ ] Set up workspace with all crates
- [ ] Define shared data structures in `unic0rn_data`
- [ ] Implement CBOR message protocol
- [ ] Basic WebSocket server setup

### Phase 2: WASM Runtime (Week 2-3)
- [ ] Integrate wasmtime/wasmer
- [ ] Implement WASM app lifecycle management
- [ ] Create stdio capture mechanism
- [ ] Build repository file structure

### Phase 3: Web UI (Week 3-4)
- [ ] Yew application scaffold
- [ ] WebSocket client implementation
- [ ] Repository browser component
- [ ] Real-time terminal output component
- [ ] App control panel

### Phase 4: Integration (Week 4-5)
- [ ] Connect UI to server via WebSocket
- [ ] Test real-time streaming
- [ ] Build example WASM applications
- [ ] Error handling and recovery

### Phase 5: Polish (Week 5-6)
- [ ] Performance optimization
- [ ] Security hardening (sandboxing)
- [ ] Documentation
- [ ] Docker deployment setup

## 🔧 Technical Stack

### Backend
- **Rust** - Core language
- **Tokio** - Async runtime
- **Axum/Warp** - Web framework
- **Wasmtime/Wasmer** - WASM runtime
- **CBOR** - Message serialization
- **UUID** - App identification
- **TOML** - Metadata format

### Frontend
- **Yew** - Rust web framework
- **web-sys** - WebSocket bindings
- **CBOR** - Message deserialization
- **Tailwind CSS** - Styling

## 📋 Metadata Schema

```toml
# app.meta.toml
[app]
name = "Hello World"
version = "1.0.0"
author = "Developer"
description = "Example WASM application"

[runtime]
memory_limit = "10MB"
timeout_seconds = 300
capabilities = ["stdio"]
```

## 🔐 Security Considerations

- WASM sandboxing with resource limits
- Memory limits per application
- CPU time restrictions
- No filesystem access by default
- Authenticated WebSocket connections
- Input validation for all API calls

## 📊 Real-time Features

- Live stdio streaming via WebSocket
- App status updates (running/stopped/crashed)
- Resource usage monitoring
- Multiple concurrent app execution
- Automatic restart on crash (optional)

## 🚦 Development Workflow

1. **Setup Development Environment**
   ```bash
   cargo new --workspace webrunner
   cd webrunner
   cargo new --lib unic0rn_data
   cargo new --lib unic0rn_web
   cargo new --bin unic0rn_server
   cargo new --lib unic0rn_hello
   ```

2. **Build & Test**
   ```bash
   cargo build --all
   cargo test --all
   ```

3. **Run Development Server**
   ```bash
   cargo run --bin unic0rn_server
   ```

4. **Build Web UI**
   ```bash
   cd unic0rn_web
   trunk serve
   ```

## 🎯 MVP Features

- [x] Repository listing
- [x] Upload WASM binary
- [x] Start/stop applications
- [x] Real-time output streaming
- [x] Basic metadata management
- [ ] Error handling
- [ ] Multiple app instances
- [ ] Resource monitoring

## 🔮 Future Enhancements

- Plugin system for WASM apps
- Inter-app communication
- Persistent storage API
- Scheduled execution
- App marketplace
- Version control integration
- Collaborative features
- Performance metrics dashboard

## 📝 Notes

- CBOR-only protocol for efficiency
- WebSocket for bidirectional real-time communication
- Focus on developer experience
- Minimal UI with maximum functionality
- Rust throughout the stack for consistency

---

**Ready to build something amazing! 🦀✨**