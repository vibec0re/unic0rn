#!/bin/bash

echo "🧪 Testing Manifest Extraction for WASI Apps"
echo "============================================"

# Build the hello_server app
echo "1. Building unic0rn_hello_server..."
cd /c0de/project/unic0rn_hello_server
cargo build --release --target wasm32-wasip2 2>&1 | tail -1

# Run the WASM with UCRN_STAGE=manifest to extract manifest
echo -e "\n2. Extracting manifest using wasmtime..."
UCRN_STAGE=manifest wasmtime run --env UCRN_STAGE=manifest ../target/wasm32-wasip2/release/unic0rn_hello_server.wasm

echo -e "\n3. Expected format:"
echo "APPv1"
echo "NAME: v1b3c0re Echo Server"
echo "AUTHOR: vibec0re"
echo "CONTACT: vibes@c0re.net"
echo "VERSION: 1.3.3.7"
echo "DESCRIPTION: WASI P2 TCP echo server with v1b3c0re transformation on port 1337!"

echo -e "\n✅ If manifest shows above, extraction works!"