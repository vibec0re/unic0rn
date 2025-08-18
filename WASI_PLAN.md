# 🦄 WASI Command Application Architecture Plan

## Vision: Pure WASI Command Apps with Environment-Based Stages

### Core Concept
- **100% Standard WASI Command Applications** (not libraries!)
- **Environment variable `UCRN_STAGE` controls behavior**
- **Two stages**: `manifest` and `main`
- **Manifest extraction happens after upload**
- **Restricted permissions for manifest stage**

## Architecture Overview

```
┌─────────────────────────────────────────────────┐
│                 WASI Command App                 │
│                (standard binary)                 │
├─────────────────────────────────────────────────┤
│                                                  │
│  fn main() {                                     │
│    match env::var("UCRN_STAGE") {               │
│      "manifest" => output_manifest(),           │
│      _ => run_application()                     │
│    }                                            │
│  }                                              │
│                                                  │
└─────────────────────────────────────────────────┘
                         ↓
          ┌──────────────┴──────────────┐
          │                             │
    UCRN_STAGE=manifest          UCRN_STAGE=main
          │                             │
          ↓                             ↓
    Output manifest               Run application
    to stdout only                with full WASI
```

## Manifest Stage

### Environment
- `UCRN_STAGE=manifest`

### Permissions (Restricted!)
- ✅ stdout only
- ❌ No filesystem access
- ❌ No network
- ❌ No stdin
- ❌ No stderr (or redirected to /dev/null)

### Output Format (stdout)
```
APPv1
NAME: Unic0rn Hello App
AUTHOR: Anniieee
CONTACT: contact @inf here
VERSION: 1.0.0
DESCRIPTION: Pure WASI app demonstrating the new architecture
```

### Security
- Minimal attack surface
- Can't read files or network
- Can't exfiltrate data
- Quick timeout (1 second max)

## Main Stage

### Environment
- `UCRN_STAGE=main` (or unset/any other value)

### Permissions
- Full WASI capabilities as configured
- stdout/stderr captured
- Normal execution

## Implementation Flow

### 1. Upload Flow
```
User uploads WASM
       ↓
Validate as WASI app
       ↓
Run with UCRN_STAGE=manifest (restricted perms)
       ↓
Parse manifest from stdout
       ↓
Cache AppManifest in repository metadata
       ↓
Store WASM file
       ↓
Return success with app UUID
```

### 2. Execution Flow
```
User requests run
       ↓
Load WASM from repository
       ↓
Run with UCRN_STAGE=main (full perms)
       ↓
Capture output via MemoryOutputPipe
       ↓
Stream to WebSocket clients
```

## SDK Changes

### For App Developers
```rust
// In unic0rn_sdk
pub fn get_stage() -> Stage {
    match std::env::var("UCRN_STAGE").as_deref() {
        Ok("manifest") => Stage::Manifest,
        _ => Stage::Main,
    }
}

pub fn output_manifest(manifest: &AppManifest) {
    println!("APPv1");
    println!("NAME: {}", manifest.name);
    println!("AUTHOR: {}", manifest.author);
    println!("CONTACT: {}", manifest.contact);
    println!("VERSION: {}", manifest.version);
    println!("DESCRIPTION: {}", manifest.description);
}
```

### Example App
```rust
use unic0rn_sdk::{get_stage, Stage, AppManifest, output_manifest};

fn main() {
    match get_stage() {
        Stage::Manifest => {
            let manifest = AppManifest {
                name: "My Cool App",
                author: "Anniieee",
                contact: "contact @inf here",
                version: "1.0.0",
                description: "Does cool things!",
            };
            output_manifest(&manifest);
        }
        Stage::Main => {
            // Regular app logic
            println!("🦄 Running application!");
        }
    }
}
```

## Runner Changes

### Manifest Extraction
```rust
// After upload, before storing
let manifest = extract_manifest(&wasm_bytes).await?;

async fn extract_manifest(wasm: &[u8]) -> Result<AppManifest> {
    // Create restricted WASI context (stdio only)
    let stdout_pipe = MemoryOutputPipe::new(4096);
    let wasi_ctx = WasiCtxBuilder::new()
        .stdout(stdout_pipe.clone())
        .env("UCRN_STAGE", "manifest")
        .build_p1();
    
    // Run with timeout
    let manifest_text = timeout(Duration::from_secs(1), 
        run_wasm_with_context(wasm, wasi_ctx)
    ).await?;
    
    // Parse manifest
    parse_manifest_format(&manifest_text)
}
```

### Regular Execution
```rust
// Normal run
let wasi_ctx = WasiCtxBuilder::new()
    .stdout(stdout_pipe.clone())
    .stderr(stderr_pipe.clone())
    .env("UCRN_STAGE", "main")  // Or omit entirely
    .inherit_env()
    .build_p1();
```

## Benefits of This Approach

### ✅ Pure WASI Standard
- No custom exports needed
- Works with any WASI runtime
- Standard wasm32-wasip1 target

### ✅ Security
- Manifest extraction is sandboxed
- No filesystem access during manifest
- Quick timeout prevents abuse

### ✅ Simplicity
- One binary handles both modes
- Environment variable is standard Unix pattern
- Clear separation of concerns

### ✅ Developer Experience
- SDK makes it trivial
- Same build process
- Test locally with `UCRN_STAGE=manifest cargo run`

## Migration Path

1. Update SDK with stage helpers ✅
2. Update hello app to use new pattern ✅
3. Modify runner for manifest extraction ✅
4. Add restricted WASI context ✅
5. Cache manifests in repository ✅
6. Remove old library exports ✅

## Future Enhancements

- Add more stages? (`UCRN_STAGE=healthcheck`)
- Manifest v2 with JSON/CBOR?
- Capability negotiation?
- Digital signatures in manifest?

## Summary

This approach gives us:
- **Pure WASI applications** (no library hacks!)
- **Secure manifest extraction** (restricted permissions)
- **Standard Unix patterns** (env vars)
- **Simple SDK** (one function to check stage)
- **Future-proof** (ready for WASI Preview 2)

n1 n1 n1 let's fucking gooooo!!! 🦄💫🚀