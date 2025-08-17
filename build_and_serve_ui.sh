#!/bin/bash

echo "🦄 Building Unic0rn WebRunner UI..."

# Build the web UI
cd /c0de/project/unic0rn_web
cargo build --target wasm32-unknown-unknown --release

# Use wasm-bindgen to generate JS bindings
if ! command -v wasm-bindgen &> /dev/null; then
    echo "Installing wasm-bindgen-cli..."
    cargo install wasm-bindgen-cli
fi

# Create dist directory
mkdir -p dist

# Generate bindings
wasm-bindgen --target web \
    --out-dir dist \
    --no-typescript \
    ../target/wasm32-unknown-unknown/release/unic0rn_web.wasm

# Create index.html
cat > dist/index.html << 'EOF'
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Unic0rn WebRunner</title>
    <style>
        body { margin: 0; padding: 0; }
    </style>
</head>
<body>
    <script type="module">
        import init from './unic0rn_web.js';
        init();
    </script>
</body>
</html>
EOF

echo "✅ Build complete! Files in unic0rn_web/dist/"
echo ""
echo "To serve the UI:"
echo "  cd unic0rn_web/dist && python3 -m http.server 8080"
echo "Or with Node.js:"
echo "  npx http-server unic0rn_web/dist -p 8080"