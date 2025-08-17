#!/bin/bash

echo "🦄 Building Unic0rn WebRunner..."

echo "📦 Building server..."
cargo build --release --bin unic0rn_server

echo "🎯 Building example WASM app..."
cd unic0rn_hello
wasm-pack build --target web --no-typescript
cd ..

echo "🌐 Building web UI..."
cd unic0rn_web
trunk build --release
cd ..

echo "✅ Build complete!"
echo ""
echo "To run:"
echo "  1. Start server: cargo run --bin unic0rn_server (port 3030)"
echo "  2. Start web UI: cd unic0rn_web && trunk serve (port 8080)"
echo "  3. Open browser: http://localhost:8080"