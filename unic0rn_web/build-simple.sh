#!/bin/bash

echo "🦄 Building Unic0rn Web UI (simple mode)..."

# Check if wasm target is installed
if ! rustup target list | grep -q "wasm32-unknown-unknown (installed)"; then
    echo "⚠️  WASM target not installed. To build the web UI properly, run:"
    echo "   rustup target add wasm32-unknown-unknown"
    echo ""
fi

# For now, just build as regular Rust to check compilation
echo "✅ Checking compilation..."
cargo check

echo ""
echo "📝 To properly build and serve the web UI:"
echo "1. Install WASM target: rustup target add wasm32-unknown-unknown"
echo "2. Install trunk: cargo install trunk"
echo "3. Run: trunk serve"
echo ""
echo "Alternative: Use wasm-pack directly:"
echo "   cargo install wasm-pack"
echo "   wasm-pack build --target web --out-dir pkg"