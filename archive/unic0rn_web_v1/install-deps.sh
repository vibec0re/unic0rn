#!/bin/bash

echo "🦄 Installing dependencies for Unic0rn Web UI..."
echo ""
echo "Installing WASM target..."
rustup target add wasm32-unknown-unknown

echo ""
echo "Installing trunk..."
cargo install trunk

echo ""
echo "✅ Dependencies installed!"
echo ""
echo "Now you can run: trunk serve"