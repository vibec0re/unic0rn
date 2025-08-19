#!/bin/bash

# Build script for Unic0rn Hello WASI app with streaming support!!

echo "🦄 Building Unic0rn Hello WASI app with STREAMING support!!"

# Build the WASI Preview1 binary
cargo build --target wasm32-wasip2 --release

# Copy to project root
echo "📦 Copying WASM..."
cp ../target/wasm32-wasip2/release/unic0rn_h1there.wasm ../unic0rn_h1there.wasm

