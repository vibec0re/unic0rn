# 🚀 WASI Preview 2 Migration Plan

## 🎯 Goal
Migrate Unic0rn WebRunner to WASI Preview 2 to enable **FULL TCP SERVER SUPPORT** with native socket capabilities! 

## 🔥 Why WASI Preview 2?

### What We Get
- ✅ **Full TCP server support** - `tcp-create-socket`, `tcp-bind`, `tcp-listen`, `tcp-accept`
- ✅ **Async I/O** - Proper async/await support with pollables
- ✅ **Component Model** - Better modularity and interfaces
- ✅ **Resource handles** - Proper resource management
- ✅ **Better streaming** - Native stream support
- ✅ **UDP support** - Full UDP socket capabilities

### Current Limitations (Preview 1)
- ❌ No server sockets (can't bind/listen)
- ❌ FD passing doesn't work properly
- ❌ Limited async support
- ❌ No component model

## 📋 Migration Steps

### Phase 1: Update Dependencies (Day 1)

#### 1.1 Update Cargo.toml
```toml
[dependencies]
wasmtime = "25.0"  # Latest with Preview 2
wasmtime-wasi = "25.0"
# Remove old preview1 specific deps
```

#### 1.2 Key Changes Needed
- `wasmtime::component::Component` instead of `Module`
- `wasmtime::component::Linker` instead of old `Linker`
- New WIT-based interfaces

### Phase 2: Update WASI Apps (Day 1-2)

#### 2.1 Build Target Change
```bash
# OLD: wasm32-wasip1
# NEW: wasm32-wasip2
rustup target add wasm32-wasip2
```

#### 2.2 Update unic0rn_hello_server
```rust
// OLD Preview 1 style
use std::net::TcpListener;
TcpListener::bind("0.0.0.0:8080")  // FAILS

// NEW Preview 2 style
use wasi::sockets::network;
use wasi::sockets::tcp;

let network = network::instance_network();
let socket = tcp::create_tcp_socket(network)?;
tcp::bind(socket, ("0.0.0.0", 8080))?;
tcp::listen(socket)?;
// Now accept() works! 🎉
```

#### 2.3 WIT Bindings
```wit
// Create hello_server.wit
package unic0rn:hello-server;

world hello-server {
  import wasi:sockets/network@0.2.0;
  import wasi:sockets/tcp@0.2.0;
  import wasi:io/streams@0.2.0;
  import wasi:cli/stdout@0.2.0;
  import wasi:cli/stderr@0.2.0;
  import wasi:cli/environment@0.2.0;
}
```

### Phase 3: Update Runner (Day 2-3)

#### 3.1 Component Loading
```rust
// OLD Preview 1
let module = Module::new(&engine, &wasm_bytes)?;

// NEW Preview 2
use wasmtime::component::{Component, Linker};
let component = Component::new(&engine, &wasm_bytes)?;
```

#### 3.2 New WASI Context Setup
```rust
use wasmtime_wasi::{WasiCtxBuilder, WasiView};
use wasmtime_wasi::bindings::Command;

// Build WASI context
let wasi = WasiCtxBuilder::new()
    .inherit_network()  // Full network access!
    .inherit_env()
    .inherit_stdio()
    .build();

// Create store with WASI
struct AppState {
    wasi: WasiCtx,
    table: ResourceTable,
}

impl WasiView for AppState {
    fn ctx(&mut self) -> &mut WasiCtx { &mut self.wasi }
    fn table(&mut self) -> &mut ResourceTable { &mut self.table }
}
```

#### 3.3 Instantiate Component
```rust
// Add WASI to linker
wasmtime_wasi::add_to_linker_async(&mut linker)?;

// Instantiate component
let instance = linker.instantiate_async(&mut store, &component).await?;

// Get command interface
let command = Command::instantiate_async(&mut store, &component, &linker).await?;

// Run the command
command.wasi_cli_run().call_run(&mut store).await?;
```

### Phase 4: Socket Support (Day 3-4)

#### 4.1 No More Preopened Sockets Needed!
```rust
// DELETE all this complexity:
// - Creating listeners in host
// - Passing FDs via env vars
// - from_raw_fd hacks

// Apps just work with normal socket APIs! 🎉
```

#### 4.2 WASI App Socket Code
```rust
// In unic0rn_hello_server/src/main.rs
use wasi::sockets::network::{Network, IpSocketAddress, Ipv4SocketAddress};
use wasi::sockets::tcp::{TcpSocket, InputStream, OutputStream};
use wasi::sockets::instance_network;
use wasi::io::poll::{poll};

fn main() -> Result<()> {
    // Get network instance
    let net = instance_network::instance_network();
    
    // Create TCP socket
    let sock = TcpSocket::new(AddressFamily::Ipv4)?;
    
    // Bind to port from manifest
    let addr = IpSocketAddress::Ipv4(Ipv4SocketAddress {
        address: (0, 0, 0, 0),  // 0.0.0.0
        port: 9090,
    });
    sock.bind(&net, addr)?;
    
    // Listen for connections
    sock.listen()?;
    println!("🚀 L157EN1N9 0N P0R7 9090!");
    
    // Accept loop
    loop {
        let (client, _addr) = sock.accept()?;
        handle_client(client)?;
    }
}
```

### Phase 5: Testing Plan (Day 4)

#### 5.1 Test Matrix
- [ ] Basic TCP echo server
- [ ] Multiple simultaneous connections
- [ ] Port binding from manifest
- [ ] Graceful shutdown
- [ ] Error handling (port in use)
- [ ] Performance (throughput)

#### 5.2 Test Commands
```bash
# Build Preview 2 WASI app
cargo build --target wasm32-wasip2 --release

# Upload and run
cargo run --package unic0rn_cli -- upload app.wasm

# Test connection
nc localhost 9090
echo "hello" | nc localhost 9090
```

## 🛠️ Implementation Checklist

### Dependencies & Setup
- [ ] Update wasmtime to 25.0+
- [ ] Update wasmtime-wasi to 25.0+
- [ ] Add wasm32-wasip2 target
- [ ] Update build scripts

### WASI Apps
- [ ] Convert unic0rn_hello_server to Preview 2
- [ ] Create WIT interface files
- [ ] Update socket code to use wasi::sockets
- [ ] Test standalone first

### Runner Updates
- [ ] Switch to Component from Module
- [ ] Update WasiCtxBuilder usage
- [ ] Implement WasiView trait
- [ ] Update linker to component::Linker
- [ ] Remove preopened socket code

### Testing
- [ ] Test TCP server binding
- [ ] Test accept loop
- [ ] Test with nc client
- [ ] Test multiple connections
- [ ] Benchmark performance

## 🚨 Breaking Changes

### For WASI Apps
- **MUST rebuild** with wasm32-wasip2 target
- Different socket API (wasi::sockets not std::net)
- Component model (exports, imports)

### For Platform
- Component loading instead of Module
- Different instantiation API
- New WASI context setup

## 📊 Risk Assessment

| Risk | Impact | Mitigation |
|------|--------|------------|
| Wasmtime API changes | High | Study migration guides |
| WASI app compatibility | Medium | Support both P1 & P2 |
| Component model complexity | Medium | Start simple, iterate |
| Performance regression | Low | Benchmark before/after |

## 🎯 Success Criteria

1. ✅ unic0rn_hello_server binds to port 9090
2. ✅ Accepts TCP connections via nc
3. ✅ Echo server works with v1b3c0re transform
4. ✅ Multiple clients can connect
5. ✅ Clean shutdown on stop

## 📚 Resources

- [WASI Preview 2 Docs](https://github.com/WebAssembly/WASI/blob/main/preview2/README.md)
- [Wasmtime Preview 2 Guide](https://docs.wasmtime.dev/api/wasmtime/component/index.html)
- [wasi-sockets Proposal](https://github.com/WebAssembly/wasi-sockets)
- [Component Model](https://component-model.bytecodealliance.org/)

## 🚀 Quick Start Commands

```bash
# Install Preview 2 target
rustup target add wasm32-wasip2

# Build with Preview 2
cargo build --target wasm32-wasip2 --release

# Generate bindings (if using wit-bindgen)
wit-bindgen rust --out-dir src/bindings hello_server.wit
```

## 💡 Key Insights

1. **Preview 2 is the future** - P1 is deprecated
2. **Components > Modules** - Better modularity
3. **Native sockets** - No more FD hacks!
4. **Async first** - Built for async/await
5. **WIT interfaces** - Type-safe bindings

## 🎉 Expected Outcome

After migration:
- TCP servers **just work** ✨
- No preopened socket complexity
- Clean, standard socket APIs
- Better performance with async
- Future-proof platform

## 📅 Timeline

- **Day 1**: Update dependencies, setup
- **Day 2**: Convert hello_server to P2
- **Day 3**: Update runner to components
- **Day 4**: Testing & debugging
- **Day 5**: Documentation & cleanup

## 🦄 L37'5 FUCK1N9 900! W451 PR3V13W 2 15 7H3 W4Y! <3 <3 <3