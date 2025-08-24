// Sandbox module - all execution happens in WASI sandbox!
pub mod wasi_native;
pub mod wasi_runtime;

use std::path::Path;
use unic0rn_data::RuntimeSelection;

/// Determines which sandbox executor to use
pub enum ExecutorType {
    /// Native WASM component/module (Rust, C, Zig compiled to WASM)
    Native,
    /// Language runtime on WASI (Python, Ruby, Node, etc.)
    Runtime { language: String, version: String },
}

/// All execution happens in WASI sandbox!
pub enum SandboxExecutor {
    Native(wasi_native::NativeExecutor),
    Runtime(wasi_runtime::RuntimeExecutor),
}

impl SandboxExecutor {
    /// Detect executor type from runtime selection
    pub fn from_runtime_selection(selection: &RuntimeSelection) -> ExecutorType {
        match selection {
            RuntimeSelection::Native => ExecutorType::Native,
            RuntimeSelection::Python { version } => ExecutorType::Runtime {
                language: "python".to_string(),
                version: version.clone(),
            },
            RuntimeSelection::Ruby { version } => ExecutorType::Runtime {
                language: "ruby".to_string(),
                version: version.clone(),
            },
            RuntimeSelection::Node { version } => ExecutorType::Runtime {
                language: "node".to_string(),
                version: version.clone(),
            },
            RuntimeSelection::Auto => {
                // Auto-detection will be handled at a higher level
                ExecutorType::Native
            }
        }
    }
    
    /// Check if bytes are WASM
    pub fn is_wasm(bytes: &[u8]) -> bool {
        is_wasm_component(bytes) || is_wasm_module(bytes)
    }
}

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