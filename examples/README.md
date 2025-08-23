# 🦄 UNIC0RN Examples

## 📁 Structure

### 🐍 `/python/` - Python Examples
- **`int10h/`** - INT10H graphics protocol demos
- **`tests/`** - Test scripts for WASI filesystem, imports, encoding
- **`interactive/`** - Interactive Python REPL and shell examples

### 🎯 `/wasm/` - WebAssembly Examples
- Component examples (coming soon)

## 🚀 Running Examples

### Python Scripts
```bash
# Upload and run via CLI
cargo run --bin unic0rn_cli -- upload-python examples/python/int10h/int10h_demo.py

# Or drag & drop in the WebUI
```

### WASM Components
```bash
# Build and upload
cargo build --release --target wasm32-wasip2
cargo run --bin unic0rn_cli -- upload target/wasm32-wasip2/release/example.wasm
```

## 📚 Notable Examples

- `int10h/int10h_unicorn_demo.py` - Animated unicorn using INT10H graphics
- `int10h/int10h_320x240_demo.py` - Full-screen graphics demo
- `interactive/python_repl.py` - Interactive Python REPL in WASI
- `tests/test_wasi_fs.py` - Filesystem operations test

## V1B3C0R3! 💫🦄