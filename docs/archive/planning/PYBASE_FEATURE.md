# 🐍 Python Base Runtime Feature Plan

## Overview
Enable Python script uploads that run on a WASI Python interpreter with stdlib support!

## Architecture

### Components
1. **Python WASI Runtime** (`_server/runtimes/python3/python.wasm`)
   - Pre-compiled Python 3.x interpreter for WASI
   - **SHARED** across all Python apps (loaded once!)
   - Requires Python stdlib mounted at `/lib/`

2. **Base Runner Script** (`base.py`)
   - Handles UCRN_STAGE environment variable
   - Extracts manifest from user script
   - Executes user Python code

3. **Python Script Upload**
   - New upload type: `.py` files
   - Creates special app entry with Python runtime
   - Stores user script in `storage/`

## Implementation Plan

### Phase 1: Python Runtime Integration
```rust
// Detect Python uploads
if filename.ends_with(".py") {
    // Create Python-based app
    let python_wasm = load_python_runtime();
    let app_metadata = extract_python_manifest(script);
    repository.add_python_app(metadata, script, python_wasm);
}
```

### Phase 2: Base.py Wrapper & Decorator
```python
# unic0rn.py - Decorator module (in runtime folder)
import functools
import json
import os

_manifest = None

def app(name, author, version, description, contact=""):
    """Decorator to mark the main function and store manifest"""
    def decorator(func):
        global _manifest
        _manifest = {
            "name": name,
            "author": author,
            "version": version,
            "description": description,
            "contact": contact
        }
        
        @functools.wraps(func)
        def wrapper(*args, **kwargs):
            return func(*args, **kwargs)
        return wrapper
    return decorator

def get_manifest():
    return _manifest

# base.py - WASI Python wrapper
import os
import sys
sys.path.insert(0, '/runtime')
sys.path.insert(0, '/storage')

def main():
    stage = os.environ.get('UCRN_STAGE', 'main')
    script_name = sys.argv[1] if len(sys.argv) > 1 else 'user_script.py'
    
    # Import user module
    module_name = script_name.replace('.py', '')
    user_module = __import__(module_name)
    
    if stage == 'manifest':
        # Run the module to populate manifest via decorator
        if hasattr(user_module, 'main'):
            # Decorator will capture manifest
            pass
        
        # Get manifest from decorator
        import unic0rn
        manifest = unic0rn.get_manifest()
        if manifest:
            print("APPv1")
            print(f"NAME: {manifest['name']}")
            print(f"AUTHOR: {manifest['author']}")
            print(f"CONTACT: {manifest.get('contact', '')}")
            print(f"VERSION: {manifest['version']}")
            print(f"DESCRIPTION: {manifest['description']}")
    else:
        # Run the actual app
        if hasattr(user_module, 'main'):
            user_module.main()

if __name__ == '__main__':
    main()
```

### Phase 3: Repository Changes

#### AppMetadata Extension
```rust
pub enum RuntimeType {
    WasmModule,      // Direct WASM (current)
    WasmComponent,   // WASI P2 Component
    PythonScript,    // Python via WASI Python runtime
}

pub struct AppMetadata {
    // ... existing fields
    pub runtime: RuntimeType,
    pub script_name: Option<String>, // For Python apps
}
```

#### Storage Structure
```
# Shared Runtime (loaded once!)
_server/
  runtimes/
    python3/
      python.wasm       # Python interpreter (20-30MB)
      lib/              # Python stdlib
      base.py           # Base wrapper script

# Per-App Storage (lightweight!)
apps/
  {uuid}/
    app.meta.toml       # Metadata with runtime: PythonScript
    app.script          # Just stores script name!
    storage/
      user_script.py    # User's Python code (few KB)
      data/            # User data files
```

### Phase 4: Runner Modifications

```rust
// Shared Python runtime bytes (loaded once!)
pub struct WasmRunner {
    engine: Engine,
    running_apps: Arc<RwLock<HashMap<Uuid, RunningApp>>>,
    python_runtime: Arc<Vec<u8>>, // Cached Python WASM bytes!
}

impl WasmRunner {
    pub fn new() -> Self {
        // Load Python runtime ONCE at startup
        let python_wasm = fs::read("_server/runtimes/python3/python.wasm")
            .expect("Python runtime not found!");
        
        Self {
            engine: Engine::new(&config),
            running_apps: Arc::new(RwLock::new(HashMap::new())),
            python_runtime: Arc::new(python_wasm), // Share bytes!
        }
    }
}

async fn run_python_app(
    engine: Engine,
    python_runtime: Arc<Vec<u8>>, // Shared bytes
    script_name: String,
    storage_dir: PathBuf,
) -> Result<()> {
    // Create NEW module instance from shared bytes
    let module = Module::new(&engine, &*python_runtime)?;
    
    // Each app gets its OWN Store and Instance!
    let wasi = WasiCtxBuilder::new()
        .preopened_dir("_server/runtimes/python3/lib", "/lib", DirPerms::READ, FilePerms::READ)?
        .preopened_dir(storage_dir, "/storage", DirPerms::all(), FilePerms::all())?
        .preopened_dir("_server/runtimes/python3", "/runtime", DirPerms::READ, FilePerms::READ)?
        .env("PYTHONPATH", "/lib:/storage")
        .arg("python")
        .arg("/runtime/base.py")
        .arg(script_name)
        .build();
    
    let mut store = Store::new(&engine, wasi);
    
    // Each Python app gets its own isolated instance!
    let instance = linker.instantiate(&mut store, &module)?;
    
    // Run in isolation
    // ...
}
```

### Phase 5: UI Updates

#### Upload Dialog Enhancement
```typescript
// Detect file type
const isPython = file.name.endsWith('.py');

if (isPython) {
    // Show Python-specific options
    // Extract manifest from docstring
    const manifest = extractPythonManifest(fileContent);
}
```

#### Python App Display
- Show 🐍 icon for Python apps
- Display "Python Script" as runtime type
- Show script name in metadata

## User Experience

### Python Script Format
```python
# my_app.py - User's Python script
import unic0rn
import sys
import datetime

@unic0rn.app(
    name="My Python App",
    author="vibec0re",
    version="1.0.0",
    description="Python app running on WASI!",
    contact="vibes@c0re.net"
)
def main():
    print("🐍 Hello from Python on WASI!")
    print(f"Python version: {sys.version}")
    
    # Can read/write files
    with open('/storage/data/output.txt', 'w') as f:
        f.write("Python was here! 🦄")
    
    # Full stdlib available
    print(f"Current time: {datetime.datetime.now()}")
    
    # Can import other modules from storage
    # import my_utils  # If you upload my_utils.py too!

if __name__ == '__main__':
    main()
```

### Upload Flow
1. User uploads `.py` file with `@unic0rn.app` decorator
2. System runs Python with `UCRN_STAGE=manifest` to extract metadata
3. Creates app entry with `runtime: PythonScript`
4. Stores script in app storage (few KB!)
5. Ready to run with shared Python runtime!

## Technical Challenges

### 1. Python WASI Binary Size
- Python.wasm is likely 20-30MB
- ✅ SOLVED: Load once into `Arc<Vec<u8>>`
- ✅ Share bytes, separate instances
- ✅ Stored in `_server/runtimes/python3/`

### 2. Stdlib Mounting
- Need complete Python stdlib
- Mount as read-only at `/lib`
- Share between all Python apps

### 3. Performance
- Python interpreter startup overhead
- Consider keeping warm instances
- May be slower than native WASM

### 4. Dependencies
- Initial version: stdlib only
- Future: pip packages via wheels?
- Virtual environments?

## Implementation Steps

### TODO List
- [ ] Verify Python WASI binary works
- [ ] Create base.py wrapper script
- [ ] Add RuntimeType enum to AppMetadata
- [ ] Implement Python app detection in upload
- [ ] Modify runner to handle Python apps
- [ ] Mount stdlib and storage directories
- [ ] Update UI for Python uploads
- [ ] Add Python icon/indicators
- [ ] Test with sample Python scripts
- [ ] Handle Python-specific errors

## Benefits
- **Lower barrier**: Write apps in Python!
- **Rich stdlib**: Full Python standard library
- **Familiar**: Most devs know Python
- **Dynamic**: No compilation needed
- **Interactive**: Could add REPL later?

## Future Enhancements
- **Package support**: pip install to app storage
- **Virtual envs**: Isolated dependencies
- **Jupyter notebooks**: .ipynb support
- **Multi-file**: Support Python packages
- **Debugging**: Python debugger integration

## Summary
This feature adds Python as a first-class citizen in Unic0rn! Users can upload `.py` files which run on a WASI Python interpreter with full stdlib support. The system handles all the complexity of mounting filesystems, managing the runtime, and extracting metadata.

**K33P 17 PYTH0N1C! 🐍🦄✨**