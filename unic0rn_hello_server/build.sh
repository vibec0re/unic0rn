#!/bin/bash
# Build script for V1B3C0R3 Echo Server

echo "🦄 Building V1B3C0R3 Echo Server..."
cargo build --release --target wasm32-wasip1

if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    echo "📦 WASM file: target/wasm32-wasip1/release/unic0rn_hello_server.wasm"
    ls -lh ../target/wasm32-wasip1/release/unic0rn_hello_server.wasm
    cp ../target/wasm32-wasip1/release/unic0rn_hello_server.wasm ../.
else
    echo "❌ Build failed!"
    exit 1
fi
