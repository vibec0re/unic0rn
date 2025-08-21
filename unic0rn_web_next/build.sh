#!/bin/bash
set -e

echo "🦄 Building unic0rn_web_next without trunk..."

# Build the WASM library
echo "📦 Building WASM..."
cargo build --release --target wasm32-unknown-unknown --lib

# Generate bindings
echo "🔗 Generating bindings..."
wasm-bindgen --target web \
    --out-dir pkg \
    --out-name unic0rn_web_next \
    ../target/wasm32-unknown-unknown/release/unic0rn_web_next.wasm

# Create a dist directory with everything needed
echo "📂 Creating dist directory..."
mkdir -p dist
cp index.html dist/
cp -r pkg dist/

# Update the index.html to use correct paths
sed -i 's|./pkg/|./pkg/|g' dist/index.html

echo "✅ Build complete!"
echo "🚀 Serve with: cd dist && python3 -m http.server 8080"
echo "   or any static file server"