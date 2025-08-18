# 🦄 Unic0rn WebRunner - Claude Commands

## Essential Commands

### 🚀 Start Server
```bash
cargo run --bin unic0rn_server
```

### 📦 Build WASI Library
```bash
cd unic0rn_hello
cargo build --release --target wasm32-wasip1
```

### 📤 Upload & Run WASI App (CLI)
```bash
cargo run --bin unic0rn_cli -- upload target/wasm32-wasip1/release/unic0rn_hello.wasm
```

### 🌐 Build & Serve WebUI
```bash
./build_and_serve_ui.sh
# Then serve: cd unic0rn_web/dist && python3 -m http.server 8080
```

### 🔧 Install WASI Target (if needed)
```bash
rustup target add wasm32-wasip1
```

## Testing Commands

### List Apps
```bash
cargo run --bin unic0rn_cli -- list
```

### Stop App
```bash
cargo run --bin unic0rn_cli -- stop <UUID>
```

### Test Upload
```bash
cargo run --bin unic0rn_cli -- test
```

## Important Files

- **WASI Library**: `/c0de/project/unic0rn_hello/src/lib.rs`
- **Server Runner**: `/c0de/project/unic0rn_server/src/runner.rs`
- **WebSocket Handler**: `/c0de/project/unic0rn_server/src/websocket.rs`
- **WebUI**: `/c0de/project/unic0rn_web/src/main.rs`
- **CLI**: `/c0de/project/unic0rn_cli/src/main.rs`

## Key Features

✅ 100% WASI-only platform (no standard WASM)
✅ WASI libraries with custom exports (`run_app`, `get_app_about`)
✅ Full std library support
✅ Output capture with MemoryOutputPipe
✅ AppBuffer for serialized data exchange
✅ Beautiful emoji-rich terminal output
✅ WebUI with real-time output display
✅ CLI with colored output

## Architecture

1. **WASI Libraries** (cdylib) export custom functions while maintaining WASI I/O
2. **AppBuffer** handles safe data exchange between host and WASI
3. **MemoryOutputPipe** captures stdout/stderr for forwarding to clients
4. **WebSocket** broadcasts output to all connected clients
5. **Timing fix** ensures output arrives before completion messages

## Troubleshooting

### No Output Captured
- Rebuild WASI library: `cargo build --release --target wasm32-wasip1`
- Ensure WASI target installed: `rustup target add wasm32-wasip1`
- Check server logs for capture messages

### WebUI Shows Old Version
- Clear browser cache
- Force refresh (Ctrl+Shift+R)
- Rebuild WebUI: `./build_and_serve_ui.sh`

### Server Already Running
```bash
pkill -f unic0rn_server
```

## VIBEC0RE COMPLETE! 💫🦄