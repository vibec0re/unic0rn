# WASI Models: Command vs Reactor vs Library 🦄

## Current Situation: Command Model (What We Have)
- **Build target**: `wasm32-wasip1` as `[[bin]]`
- **Entry point**: Only `_start` function exported
- **Lifecycle**: Run once, exit when done
- **Exports**: Just `_start` and `memory` - that's it!
- **Use case**: CLI tools, one-shot programs
- **Metadata extraction**: Can't call custom functions! Must use env vars or file I/O

## Reactor Model (The Alternative)
- **Build target**: Same `wasm32-wasip1` BUT...
- **Entry point**: `_initialize` instead of `_start`
- **Lifecycle**: Initialize once, then can call exported functions multiple times!
- **Exports**: Can export custom functions like `get_app_about()`, `process_data()`, etc.
- **Use case**: Long-running services, request handlers, plugins
- **How to enable**: Add to `.cargo/config.toml`:
  ```toml
  [target.wasm32-wasip1]
  rustflags = ["-C", "link-arg=--export-table"]
  ```
  And in code: `#[export_name = "my_function"]`
- **Metadata extraction**: Can call `get_app_about()` directly after initialization!

### Reactor vs Command
- **Command**: Like running `./myapp` - runs main(), exits
- **Reactor**: Like loading a library - initialize, then call functions as needed
- **Key difference**: Reactor keeps state between calls, command doesn't

## Option 1: WASI Library (cdylib with WASI)
- **Build target**: `wasm32-wasip1` as `[lib]` with `crate-type = ["cdylib"]`
- **Entry point**: No automatic entry point
- **Exports**: ALL your `#[export_name]` functions are available!
- **Use case**: Libraries that happen to use WASI features (files, stdio, etc.)
- **Problem**: No `_start`, so you need custom runner logic
- **Metadata extraction**: Trivial - just call `get_app_about()` directly!

### How Option 1 Would Look:
```
Cargo.toml:
  [lib]
  crate-type = ["cdylib"]
  
lib.rs:
  #[export_name = "run_app"]
  pub fn run_app() { /* main logic */ }
  
  #[export_name = "get_app_about"]  
  pub fn get_app_about() -> (i32, i32) { /* return metadata */ }
```

Then your platform would:
1. Instantiate with WASI imports
2. Call `get_app_about()` for metadata
3. Call `run_app()` to execute

## The Tradeoffs <3

### Command Model (Current)
✅ Standard WASI - works everywhere  
✅ Simple mental model - it's just a program  
❌ Can't export custom functions  
❌ Metadata extraction is hacky  

### Reactor Model  
✅ Can export custom functions!  
✅ Keep state between calls  
✅ Perfect for plugins/extensions  
❌ Not standard yet (WASI Preview 2 thing)  
❌ More complex lifecycle  

### WASI Library (Option 1)
✅ Maximum flexibility - export anything!  
✅ Easy metadata extraction  
❌ Not a "real" WASI app - it's a library  
❌ Need custom runner logic  
❌ Loses the simplicity of "just run it"  

## Recommendation for Unic0rn 🦄

**For now**: Stick with Command model + env var approach for metadata
- It's standard WASI
- Works with any WASI runtime
- Clear separation: runtime vs metadata extraction

**Future**: When WASI Component Model lands (Preview 2+)
- Components can export interfaces
- Built-in support for multiple exports
- Best of both worlds!

**If you REALLY need exports now**: Use Reactor model
- Add reactor flags to build
- Change platform to call `_initialize` then custom functions
- But you're pioneering here! 🚀

## The Real Answer <3 <3

WASI is evolving! The limitation of "only _start" is because WASI Preview 1 follows the POSIX process model. WASI Preview 2 with Component Model will fix this completely. Until then, we're working within the constraints of "WASM pretending to be a Unix process" 😅

The env var approach for metadata is actually quite elegant - it's how real Unix programs handle special modes (think `--version`, `--help`, etc.)!