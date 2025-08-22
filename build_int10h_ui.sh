#!/bin/bash
cd /c0de/project
cargo install wasm-bindgen-cli 2>/dev/null
export PATH=$PATH:~/.cargo/bin:/root/.cargo/bin
wasm-bindgen --target web --out-dir unic0rn_web_next/dist target/wasm32-unknown-unknown/release/unic0rn_web_next.wasm
echo "✅ WebUI built! Files in unic0rn_web_next/dist/"