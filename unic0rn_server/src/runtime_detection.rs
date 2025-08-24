use std::path::Path;
use unic0rn_data::RuntimeSelection;

/// Detect runtime based on file content and name
pub fn detect_runtime(data: &[u8], filename: &str) -> RuntimeSelection {
    // 1. Check if it's WASM (magic bytes)
    if is_wasm_component(data) || is_wasm_module(data) {
        return RuntimeSelection::Native;
    }
    
    // 2. Check file extension
    if let Some(ext) = Path::new(filename).extension() {
        let ext_str = ext.to_string_lossy().to_lowercase();
        match ext_str.as_str() {
            "py" | "pyw" => {
                return RuntimeSelection::Python { 
                    version: "3.13".to_string() 
                };
            },
            "rb" | "ruby" => {
                return RuntimeSelection::Ruby { 
                    version: "3.3".to_string() 
                };
            },
            "js" | "mjs" | "cjs" => {
                return RuntimeSelection::Node { 
                    version: "20.11".to_string() 
                };
            },
            _ => {}
        }
    }
    
    // 3. Check shebang (first line)
    if let Some(first_line_bytes) = data.split(|&b| b == b'\n').next() {
        if let Ok(first_line) = std::str::from_utf8(first_line_bytes) {
            // Check for shebang patterns
            if first_line.starts_with("#!") {
                if first_line.contains("python") {
                    return RuntimeSelection::Python { 
                        version: "3.13".to_string() 
                    };
                }
                if first_line.contains("ruby") {
                    return RuntimeSelection::Ruby { 
                        version: "3.3".to_string() 
                    };
                }
                if first_line.contains("node") {
                    return RuntimeSelection::Node { 
                        version: "20.11".to_string() 
                    };
                }
            }
        }
    }
    
    RuntimeSelection::Auto // Couldn't detect
}

/// Check if bytes are a WASM component (P2)
pub fn is_wasm_component(bytes: &[u8]) -> bool {
    // WASM magic: \0asm
    if bytes.len() < 8 {
        return false;
    }
    
    // Check WASM magic bytes
    if bytes[0..4] != [0x00, 0x61, 0x73, 0x6d] {
        return false;
    }
    
    // Check for component (0x0d = component version)
    bytes[4] == 0x0d
}

/// Check if bytes are a WASM module (P1)
pub fn is_wasm_module(bytes: &[u8]) -> bool {
    // WASM magic: \0asm
    if bytes.len() < 8 {
        return false;
    }
    
    // Check WASM magic bytes
    if bytes[0..4] != [0x00, 0x61, 0x73, 0x6d] {
        return false;
    }
    
    // Check for module (0x01 = module version)
    bytes[4] == 0x01
}

/// Get list of available runtimes
pub fn get_available_runtimes(runtime_dir: &Path) -> Vec<unic0rn_data::RuntimeInfo> {
    let mut runtimes = vec![];
    
    // Always available: Native WASM
    runtimes.push(unic0rn_data::RuntimeInfo {
        name: "native".to_string(),
        display_name: "Native WASM".to_string(),
        icon: "⚡".to_string(),
        version: "P1/P2".to_string(),
        size_mb: 0,
        available: true,
    });
    
    // Check for Python
    let python_wasm = runtime_dir.join("python3/python.wasm");
    if python_wasm.exists() {
        let size_mb = std::fs::metadata(&python_wasm)
            .map(|m| m.len() / 1_048_576)
            .unwrap_or(0);
        
        runtimes.push(unic0rn_data::RuntimeInfo {
            name: "python".to_string(),
            display_name: "Python".to_string(),
            icon: "🐍".to_string(),
            version: "3.13".to_string(),
            size_mb,
            available: true,
        });
    } else {
        runtimes.push(unic0rn_data::RuntimeInfo {
            name: "python".to_string(),
            display_name: "Python".to_string(),
            icon: "🐍".to_string(),
            version: "3.13".to_string(),
            size_mb: 28,
            available: false,
        });
    }
    
    // Check for Ruby (future)
    let ruby_wasm = runtime_dir.join("ruby3/ruby.wasm");
    runtimes.push(unic0rn_data::RuntimeInfo {
        name: "ruby".to_string(),
        display_name: "Ruby".to_string(),
        icon: "💎".to_string(),
        version: "3.3".to_string(),
        size_mb: 0,
        available: ruby_wasm.exists(),
    });
    
    // Check for Node (future)
    let node_wasm = runtime_dir.join("node/node.wasm");
    runtimes.push(unic0rn_data::RuntimeInfo {
        name: "node".to_string(),
        display_name: "Node.js".to_string(),
        icon: "🟢".to_string(),
        version: "20.11".to_string(),
        size_mb: 0,
        available: node_wasm.exists(),
    });
    
    runtimes
}