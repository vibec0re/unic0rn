#!/bin/bash

echo "🦄 Building Hello WASM app..."

cd unic0rn_hello

# Check if wasm32 target is available
if rustup target list --installed | grep -q wasm32-unknown-unknown; then
    echo "Building with cargo..."
    cargo build --target wasm32-unknown-unknown --release
    cp target/wasm32-unknown-unknown/release/unic0rn_hello.wasm ../hello.wasm
    echo "✅ Built hello.wasm"
else
    echo "WASM target not installed. Creating a minimal WASM file..."
    
    # Create a minimal valid WASM module using WAT (WebAssembly Text)
    cat > hello.wat << 'EOF'
(module
  (import "env" "display_send" (func $display_send (param i32 i32)))
  
  (memory (export "memory") 1)
  
  (data (i32.const 0) "Hello from WASM!\n")
  (data (i32.const 20) "Count: 1\n")
  (data (i32.const 30) "Count: 2\n")
  (data (i32.const 40) "Count: 3\n")
  (data (i32.const 50) "Done!\n")
  
  (func (export "main")
    ;; Send "Hello from WASM!"
    (call $display_send (i32.const 0) (i32.const 17))
    
    ;; Send counts
    (call $display_send (i32.const 20) (i32.const 9))
    (call $display_send (i32.const 30) (i32.const 9))
    (call $display_send (i32.const 40) (i32.const 9))
    
    ;; Send "Done!"
    (call $display_send (i32.const 50) (i32.const 6))
  )
)
EOF

    # Check if wat2wasm is available
    if command -v wat2wasm &> /dev/null; then
        wat2wasm hello.wat -o ../hello.wasm
        echo "✅ Created hello.wasm from WAT"
    else
        echo "wat2wasm not found. Creating hex-encoded WASM..."
        
        # Create a minimal WASM binary directly (magic number + minimal module)
        # This is a pre-compiled minimal WASM that prints hello
        python3 << 'PYTHON'
import struct

# WASM magic number and version
wasm = b'\x00asm\x01\x00\x00\x00'

# Type section
wasm += b'\x01\x07\x01\x60\x02\x7f\x7f\x00'  # func type: (i32, i32) -> ()

# Import section  
wasm += b'\x02\x14\x01\x03env\x0cdisplay_send\x00\x00'

# Function section
wasm += b'\x03\x02\x01\x00'  # 1 function of type 0

# Memory section
wasm += b'\x05\x03\x01\x00\x01'  # 1 page min

# Export section
wasm += b'\x07\x0b\x02\x04main\x00\x00\x06memory\x02\x00'

# Code section
wasm += b'\x0a\x1a\x01\x18\x00'  # function body
wasm += b'\x41\x00\x41\x0e\x10\x00'  # i32.const 0, i32.const 14, call 0
wasm += b'\x41\x10\x41\x08\x10\x00'  # i32.const 16, i32.const 8, call 0  
wasm += b'\x41\x20\x41\x05\x10\x00'  # i32.const 32, i32.const 5, call 0
wasm += b'\x0b'  # end

# Data section
wasm += b'\x0b\x2b\x03'  # 3 data segments
wasm += b'\x00\x41\x00\x0b\x0e'  # offset 0
wasm += b'Hello WASM!\n\x00'
wasm += b'\x00\x41\x10\x0b\x08'  # offset 16
wasm += b'Count!\n\x00'
wasm += b'\x00\x41\x20\x0b\x05'  # offset 32
wasm += b'Done!\x00'

with open('../hello.wasm', 'wb') as f:
    f.write(wasm)
    
print("✅ Created minimal hello.wasm")
PYTHON
    fi
fi

echo ""
echo "📦 WASM file ready at: hello.wasm"
echo "   You can upload this file to the WebRunner UI!"