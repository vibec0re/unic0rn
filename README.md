# 🦄 Unic0rn WebRunner

A real-time WebAssembly application platform with Rust UI and streaming capabilities.

## Quick Start

```bash
# Build everything
./build.sh

# Start the server
cargo run --bin unic0rn_server

# In another terminal, serve the web UI
cd unic0rn_web
trunk serve
```

## Architecture

- **unic0rn_data** - Shared data structures and CBOR protocol
- **unic0rn_server** - WebSocket API server with WASM runtime
- **unic0rn_web** - Yew-based web UI
- **unic0rn_hello** - Example WASM application

## Features

- ✨ Real-time stdio streaming via WebSocket
- 🚀 WASM application management (start/stop/monitor)
- 📦 Repository system with UUID-based storage
- 🔌 CBOR-only WebSocket protocol
- 🎨 Modern Rust UI with Yew framework

## Development

```bash
# Run tests
cargo test --all

# Watch mode for web UI
cd unic0rn_web
trunk watch

# Build WASM example
cd unic0rn_hello
wasm-pack build --target web
```

## API

WebSocket endpoint: `ws://localhost:3030/ws`

All messages use CBOR encoding. See `unic0rn_data` for message types.