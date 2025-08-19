#!/bin/bash

# Build script for Unic0rn Hello - WASI P2 Component

# Check if wasm32-wasip2 target is installed
if ! rustup target list --installed | grep -q "wasm32-wasip2"; then
    echo "❌ WASI Preview2 target not installed!"
    echo "Please run: rustup target add wasm32-wasip2"
    exit 1
fi

echo "🦄 Building Unic0rn Hello as P2 Component!"

# Build the WASI Preview2 Component
cargo build --target wasm32-wasip2 --release

# Copy to project root
echo "📦 Copying WASM..."
cp ../target/wasm32-wasip2/release/unic0rn_hello.wasm ../unic0rn_hello.wasm

echo "✅ Built P2 Component! Output: ../unic0rn_hello.wasm"