#!/bin/bash

set -e  # Exit on error

echo "🦄 Building Unic0rn Hello WASM..."
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check Rust installation
if ! command -v rustc &> /dev/null; then
    echo -e "${RED}❌ Rust not installed!${NC}"
    echo "Install from: https://rustup.rs/"
    exit 1
fi

# Check and install WASM target if needed
if ! rustup target list --installed | grep -q wasm32-unknown-unknown; then
    echo -e "${YELLOW}⚠️  WASM target not installed${NC}"
    echo "Installing wasm32-unknown-unknown target..."
    
    rustup target add wasm32-unknown-unknown
    
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✅ WASM target installed!${NC}"
    else
        echo -e "${RED}❌ Failed to install WASM target${NC}"
        echo ""
        echo "Try manually:"
        echo "  rustup target add wasm32-unknown-unknown"
        echo ""
        echo "See RUST_FIX.md for more help!"
        exit 1
    fi
fi

# Build with cargo
echo "Building with cargo..."

# Try workspace build first (if in workspace)
if [ -f ../Cargo.toml ] && grep -q "\[workspace\]" ../Cargo.toml 2>/dev/null; then
    echo "Building in workspace mode..."
    cd ..
    cargo build --package unic0rn_hello --target wasm32-unknown-unknown --release
    BUILD_RESULT=$?
    WASM_FILE="target/wasm32-unknown-unknown/release/unic0rn_hello.wasm"
    cd unic0rn_hello
else
    cargo build --target wasm32-unknown-unknown --release
    BUILD_RESULT=$?
    WASM_FILE="target/wasm32-unknown-unknown/release/unic0rn_hello.wasm"
fi

if [ $BUILD_RESULT -eq 0 ]; then
    echo -e "${GREEN}✅ Build successful!${NC}"
    
    # Check both possible locations
    if [ ! -f "$WASM_FILE" ]; then
        # Check workspace location
        WASM_FILE="../target/wasm32-unknown-unknown/release/unic0rn_hello.wasm"
    fi
    if [ -f "$WASM_FILE" ]; then
        cp "$WASM_FILE" ../hello.wasm
        
        # Get file info
        SIZE=$(ls -lh ../hello.wasm | awk '{print $5}')
        echo ""
        echo "📦 Output files:"
        echo "   $WASM_FILE"
        echo "   ../hello.wasm (ready to upload)"
        echo ""
        echo "📊 File size: $SIZE"
        
        # Try to show exports if tools available
        echo ""
        if command -v wasm-objdump &> /dev/null; then
            echo "📋 Exported functions:"
            wasm-objdump -x ../hello.wasm | grep "Export" | grep "func" | awk '{print "   - " $3}'
        elif command -v wasm2wat &> /dev/null; then
            echo "📋 Exports found:"
            wasm2wat ../hello.wasm 2>/dev/null | grep "(export" | head -5
        else
            echo "📋 Expected exports:"
            echo "   - get_metadata() -> Metadata struct pointer"
            echo "   - main() -> Entry point"
        fi
        
        echo ""
        echo -e "${GREEN}🚀 Ready to upload to Unic0rn WebRunner!${NC}"
    else
        echo -e "${RED}❌ WASM file not found at expected location${NC}"
        exit 1
    fi
else
    echo -e "${RED}❌ Build failed!${NC}"
    echo ""
    echo "Common fixes:"
    echo "1. Check Rust code for errors"
    echo "2. Try: cargo clean"
    echo "3. See RUST_FIX.md for help"
    exit 1
fi

# Optional: Optimize size with wasm-opt if available
if command -v wasm-opt &> /dev/null; then
    echo ""
    echo "Optimizing with wasm-opt..."
    wasm-opt -Oz ../hello.wasm -o ../hello-opt.wasm
    if [ -f ../hello-opt.wasm ]; then
        mv ../hello-opt.wasm ../hello.wasm
        NEW_SIZE=$(ls -lh ../hello.wasm | awk '{print $5}')
        echo -e "${GREEN}✅ Optimized to $NEW_SIZE${NC}"
    fi
fi