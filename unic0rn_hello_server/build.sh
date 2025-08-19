#!/bin/bash

# Build V1B3C0R3 Echo Server (WASI Preview 2 Component)
echo "🦄 Building V1B3C0R3 Echo Server P2..."
echo "🚀 WASI Preview 2 Component (TCP support!)"

cargo build --release --target wasm32-wasip2

if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    
    # Copy from workspace target to parent directory for easy upload
    cp ../target/wasm32-wasip2/release/unic0rn_hello_server.wasm ../unic0rn_hello_server.wasm
    
    echo "📦 Output: ../unic0rn_hello_server.wasm"
    echo "🔌 TCP Server will bind to port 1337 (l33t!)"
    echo "💫 Text transformation: hello → h3ll0"
    echo "📤 Upload with: cargo run --bin unic0rn_cli -- upload ../unic0rn_hello_server.wasm"
else
    echo "❌ Build failed!"
    exit 1
fi