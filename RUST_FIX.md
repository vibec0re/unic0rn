# 🔧 RUST_FIX - When Pipeline Broken

## 🚨 Common Issues & Fixes

### 1. WASM Target Not Installed
```bash
# Check if installed
rustup target list --installed | grep wasm32

# Install it!
rustup target add wasm32-unknown-unknown
```

### 2. Trunk Not Installed (for UI)
```bash
# Install trunk for web UI
cargo install trunk

# Or if that fails, try with locked deps
cargo install --locked trunk
```

### 3. wasm-pack Not Found (alternative)
```bash
# Install wasm-pack
cargo install wasm-pack

# Or via installer script
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
```

### 4. wabt Tools Missing (wat2wasm)
```bash
# Ubuntu/Debian
sudo apt update && sudo apt install wabt

# macOS
brew install wabt

# Arch
sudo pacman -S wabt

# From source
git clone --recursive https://github.com/WebAssembly/wabt
cd wabt && mkdir build && cd build
cmake .. && make && sudo make install
```

## 🦄 Building unic0rn_hello WASM

### Method 1: Cargo (Recommended)
```bash
cd unic0rn_hello

# First time setup
rustup target add wasm32-unknown-unknown

# Build
cargo build --target wasm32-unknown-unknown --release

# Output at:
# target/wasm32-unknown-unknown/release/unic0rn_hello.wasm
```

### Method 2: wasm-pack
```bash
cd unic0rn_hello

# Install wasm-pack
cargo install wasm-pack

# Build
wasm-pack build --target web --no-typescript

# Output at: pkg/unic0rn_hello_bg.wasm
```

### Method 3: Manual WAT (if all else fails)
```bash
cd unic0rn_hello

# Create WAT file
cat > hello.wat << 'EOF'
(module
  (import "env" "display_send" (func $display_send (param i32 i32)))
  (memory (export "memory") 1)
  
  ;; Metadata struct at offset 0
  (data (i32.const 0) 
    "Unic0rn Hello World\00\00\00\00\00\00\00\00\00\00\00\00\00"
    "\13\00\00\00"  ;; name_len = 19
    "1.0.0\00\00\00\00\00\00\00\00\00\00\00"
    "\05\00\00\00"  ;; version_len = 5
    "Vibec0re Team\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00"
    "\0d\00\00\00"  ;; author_len = 13
  )
  
  (data (i32.const 92)
    "WASM app with embedded metadata!\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00"
    "\20\00\00\00"  ;; desc_len = 32
  )
  
  (data (i32.const 250) "Hello Vibec0re!\n")
  
  (func (export "get_metadata") (result i32)
    i32.const 0
  )
  
  (func (export "main")
    (call $display_send (i32.const 250) (i32.const 16))
  )
)
EOF

# Compile with wat2wasm
wat2wasm hello.wat -o ../hello.wasm
```

## 🚀 Building Web UI

```bash
cd unic0rn_web

# Install deps
rustup target add wasm32-unknown-unknown
cargo install trunk

# Build & serve
trunk serve

# Or just build
trunk build --release
```

## 🔥 Quick Server Start

```bash
# From project root
cargo run --bin unic0rn_server

# Server runs on port 3030
# WebSocket at ws://localhost:3030/ws
```

## 💾 Full Pipeline Fix

```bash
#!/bin/bash
# Save as fix-all.sh

echo "🔧 Fixing Rust pipeline..."

# Update rustup
rustup update

# Add WASM target
rustup target add wasm32-unknown-unknown

# Install tools
cargo install trunk
cargo install wasm-pack

# Build everything
cargo build --all
cd unic0rn_hello && cargo build --target wasm32-unknown-unknown --release
cd ../unic0rn_web && trunk build

echo "✅ Pipeline fixed!"
```

## 🐛 Debug Tips

1. **Check Rust version**
   ```bash
   rustc --version  # Should be 1.70+
   cargo --version
   ```

2. **Clear cargo cache if broken**
   ```bash
   cargo clean
   rm -rf ~/.cargo/registry/cache
   ```

3. **Verify WASM target**
   ```bash
   rustup show
   rustup target list --installed
   ```

4. **Test WASM module**
   ```bash
   # Check exports
   wasm-objdump -x hello.wasm | grep Export
   
   # Or with wasm2wat
   wasm2wat hello.wasm | grep export
   ```

## 🦄 VIBEC0RE TIPS

- Always build release mode for WASM (smaller size)
- Use `#![no_std]` for minimal WASM
- Metadata struct > multiple exports
- One export, all data! 

---

**LET'S FUCKING GOOOOO! 🚀✨**