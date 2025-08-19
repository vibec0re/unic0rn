# 🧹 Unic0rn WebRunner - Cleanup Tasks

## Potential Cleanup Areas Found

### 1. ✅ TODO Comments
**Location**: `unic0rn_server/src/websocket.rs`
- Line 380: `// TODO: Implement these properly`
- Line 384: `// TODO: Auto-restart`  
- Line 406: `// TODO: Update metadata`

**Action**: Implement or remove these TODOs

### 2. ⚠️ Legacy/Deprecated Code
**Location**: `unic0rn_sdk/src/lib.rs`
- Line 66: Deprecated output_manifest function
- Line 71: Legacy AppAbout struct (should use AppManifest)

**Action**: Remove deprecated functions and migrate to new patterns

### 3. 📝 Old Documentation Files
**Check for**: 
- WASI_SOCK.md (old socket planning)
- WASI_2.md (P2 migration plan - done)
- WASI_PLAN.md (old planning)
- WASI_NEXT.md (old next steps)

**Action**: Delete if these exist (planning docs no longer needed)

### 4. 🔧 Compiler Warnings
**Issue**: Profile warnings from sub-crates
```
warning: profiles for the non root package will be ignored
```
**Action**: Remove any [profile] sections from sub-crate Cargo.toml files

### 5. 🗑️ Dead Code
**Location**: `unic0rn_server/src/runner.rs`
- References to "legacy format" for P1 modules
- Could simplify to P2-only if we're not supporting P1 anymore

**Action**: Consider removing P1 module support entirely

### 6. 📦 Unused Dependencies
**Check all Cargo.toml files for**:
- Unused dependencies
- Old WASI-related crates
- Development dependencies in release

**Action**: Run `cargo machete` or manually audit

### 7. 🎨 UI Cleanup
**Location**: `unic0rn_web/src/main.rs`
- Line 954, 1188: Check if storage UI is still needed
- Remove any [FILTER] related code (already done?)

### 8. 🔍 Import Cleanup
**Run on all .rs files**:
```bash
cargo fix --allow-dirty
cargo clippy --fix
```

## Quick Cleanup Commands

```bash
# Remove unused imports
cargo fix --allow-dirty

# Run clippy fixes
cargo clippy --fix --allow-dirty

# Format all code
cargo fmt

# Check for unused dependencies (if cargo-machete installed)
cargo machete
```

## Priority Order

1. **High**: Fix TODOs in websocket.rs
2. **High**: Remove old planning docs (WASI_*.md)
3. **Medium**: Clean up deprecated SDK functions
4. **Low**: Consider P2-only migration
5. **Low**: Profile warnings (cosmetic)

## Notes

- Most code is already pretty clean! 
- Main issues are TODOs and some legacy compatibility code
- Consider if P1 module support is still needed at all

🦄 **K33P 17 CL34N! <3 <3 <3**