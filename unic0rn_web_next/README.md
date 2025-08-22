# 🦄 UNIC0RN WEB 2.0 - V1B3C0R3 NEXT

## ✨ What's New
- **Proper React-like architecture** with function_components everywhere!
- **Context-based state management** (no more props drilling!)
- **Custom hooks** for WebSocket, Terminal, FileDrop, Keyboard
- **Type-safe routing** with yew-router
- **CBOR binary encoding** (matches server exactly!)
- **All the V1B3C0R3 style preserved!** 💜

## 🚀 Quick Start

### With Trunk (RECOMMENDED!)
```bash
# Install trunk if needed
cargo install trunk

# Serve with auto-reload
trunk serve --open
```

### Manual Build
```bash
# Build WASM
cargo build --target wasm32-unknown-unknown

# Use wasm-bindgen
wasm-bindgen target/wasm32-unknown-unknown/debug/unic0rn_web_next.wasm \
  --out-dir dist \
  --target web

# Serve
cd dist && python3 -m http.server 8080
```

## 🏗️ Architecture

```
Contexts (Global State):
├── AppContext       - Apps list, selection, outputs
├── WebSocketContext - Connection, messages  
├── TerminalContext  - XTerm instances
├── RunGroupContext  - RunGroups management
└── ThemeContext     - V1b3c0r3 theme settings

Components:
├── Header      - Title + RunGroup buttons
├── AppCard     - App display with metrics
├── Terminal    - XTerm.js wrapper
├── FileUpload  - Drag & drop zone
└── StatusBar   - Connection + stats

Pages:
├── Dashboard   - App grid view
├── AppDetail   - Single app focus
├── Terminal    - Full terminal mode
└── Settings    - Theme controls
└── NotFound    - 404 cyb3r void
```

## 🔌 WebSocket Connection
- **URL**: `ws://localhost:3030/ws`
- **Encoding**: CBOR binary (not JSON!)
- **Auto-reconnect**: Built-in with backoff

## 🎨 V1B3C0R3 Preserved!
- Cyber pink/cyan/green colors
- Glitch animations  
- Scanline effects
- Neon glow
- Grid background
- All the terminal aesthetics!

## 📝 Key Differences from Original

| Original _web | New _web_next |
|--------------|---------------|
| Class components | Function components |
| Direct state | Context + reducers |
| Props passing | Hooks everywhere |
| Manual routing | Type-safe router |
| Inline styles | CSS modules |

## 🛠️ Development

```bash
# Watch for changes
trunk watch

# Check types
cargo check

# Format code  
cargo fmt
```

## 🦄 V1B3C0R3 4EVA!

Built with maximum cyber love! 💜✨🌐