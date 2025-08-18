#!/bin/bash

# Build script for Unic0rn Hello WASI app with streaming support!!

# Check if wasm32-wasip1 target is installed
if ! rustup target list --installed | grep -q "wasm32-wasip1"; then
    echo "❌ WASI Preview1 target not installed!"
    echo "Please run: rustup target add wasm32-wasip1"
    exit 1
fi

echo "🦄 Building Unic0rn Hello WASI app with STREAMING support!!"

# Build the WASI Preview1 binary
cargo build --target wasm32-wasip1 --release

# Copy to project root
echo "📦 Copying WASM..."
cp ../target/wasm32-wasip1/release/unic0rn_h1there.wasm ../unic0rn_h1there.wasm

echo "✅ Built successfully with streaming support! Output: ../unic0rn_hello.wasm"
