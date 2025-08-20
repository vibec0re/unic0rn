# 🦄 Unic0rn WebRunner - Claude Commands

## Essential Commands

### 🚀 Start Server
```bash
cargo run --bin unic0rn_server
```

### 📦 Build WASI P2 Component
```bash
cd unic0rn_hello
cargo build --release --target wasm32-wasip2
```

### 📤 Upload & Run WASI App (CLI)
```bash
# Upload WASM app
cargo run --bin unic0rn_cli -- upload target/wasm32-wasip2/release/unic0rn_hello.wasm

# Upload Python script 🐍
cargo run --bin unic0rn_cli -- upload-python my_script.py
```

### 🌐 Build & Serve WebUI
```bash
# Option 1: Use trunk (RECOMMENDED! 🔥)
# First install trunk if needed: cargo install trunk
trunk serve --open
# Trunk handles building and serving automatically!

# Option 2: Build script
./build_and_serve_ui.sh
# Then serve: cd unic0rn_web/dist && python3 -m http.server 8080
```

### 🔧 Install WASI Target (if needed)
```bash
rustup target add wasm32-wasip2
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

- **WASI Apps**: `/c0de/project/unic0rn_hello/src/main.rs`
- **TCP Server**: `/c0de/project/unic0rn_hello_server/src/main.rs`
- **Server Runner**: `/c0de/project/unic0rn_server/src/runner.rs`
- **WebSocket Handler**: `/c0de/project/unic0rn_server/src/websocket.rs`
- **WebUI**: `/c0de/project/unic0rn_web/src/main.rs`
- **CLI**: `/c0de/project/unic0rn_cli/src/main.rs`

## Key Features

✅ WASI Preview 2 Components (P2 only!)
✅ Python script support! 🐍 (27MB WASI runtime)
✅ Auto-detection of Module vs Component vs Python
✅ Real-time streaming output capture
✅ TCP server support (port 1337!)
✅ Beautiful emoji-rich terminal output
✅ WebUI with drag-and-drop for WASM & Python
✅ CLI with colored output
✅ v1b3c0re text transformation

## Architecture

1. **WASI P2 Components** run with full std library support
2. **StreamWriter** handles real-time output streaming
3. **Auto-detection** checks magic bytes (0x0d for components)
4. **WebSocket** broadcasts output to all connected clients
5. **TCP binding** happens at OS level (escapes sandbox!)

## Troubleshooting

### No Output Captured
- Rebuild as P2: `cargo build --release --target wasm32-wasip2`
- Ensure P2 target installed: `rustup target add wasm32-wasip2`
- Check server logs for streaming messages

### WebUI Shows Old Version
- Clear browser cache
- Force refresh (Ctrl+Shift+R)
- Rebuild WebUI: `./build_and_serve_ui.sh`

### Server Already Running
```bash
pkill -f unic0rn_server
```

## V1B3C0R3 C0MPL373! 💫🦄