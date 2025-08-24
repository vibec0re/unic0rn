// Sandbox module - all execution happens in WASI sandbox!
pub mod wasi_native;
pub mod wasi_runtime;

pub use wasi_native::WasiNativeExecutor;
pub use wasi_runtime::WasiRuntimeExecutor;

use std::path::Path;
use unic0rn_data::RuntimeSelection;


/// Check if bytes are a WASM component (P2)
pub fn is_wasm_component(bytes: &[u8]) -> bool {
    if bytes.len() < 8 {
        return false;
    }
    
    // Check WASM magic bytes: \0asm
    bytes[0..4] == [0x00, 0x61, 0x73, 0x6d] && bytes[4] == 0x0d
}

/// Check if bytes are a WASM module (P1)
pub fn is_wasm_module(bytes: &[u8]) -> bool {
    if bytes.len() < 8 {
        return false;
    }
    
    // Check WASM magic bytes: \0asm
    bytes[0..4] == [0x00, 0x61, 0x73, 0x6d] && bytes[4] == 0x01
}