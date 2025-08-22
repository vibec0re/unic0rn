#!/bin/bash
set -e

echo "🦄 Building unic0rn_web_next..."

# Build the WASM binary
cd unic0rn_web_next
wasm-pack build --target web --out-dir dist/pkg --no-typescript

# Create index.html if it doesn't exist
if [ ! -f dist/index.html ]; then
    cat > dist/index.html << 'EOF'
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>UNIC0RN_v4.2.0 - V1B3C0R3::ENGAGED</title>
    <link data-trunk rel="css" href="/styles.css">
    <style>
        :root {
            --void-black: #0a0a0a;
            --terminal-gray: #1a1a1a;
            --grid-lines: #2a2a2a;
            --text-primary: #e0e0e0;
            --text-muted: #808080;
            --cyber-cyan: #00ffff;
            --cyber-pink: #ff007f;
            --matrix-green: #00ff00;
            --error-red: #ff3333;
            --warning-amber: #ffaa00;
        }
        
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        
        body {
            font-family: 'Courier New', monospace;
            background: var(--void-black);
            color: var(--text-primary);
            overflow: hidden;
        }
        
        .cyber-btn {
            background: var(--terminal-gray);
            border: 1px solid var(--grid-lines);
            color: var(--text-primary);
            padding: 0.5rem 1rem;
            cursor: pointer;
            transition: all 0.2s;
            font-family: inherit;
        }
        
        .cyber-btn:hover {
            border-color: var(--cyber-cyan);
            color: var(--cyber-cyan);
            box-shadow: 0 0 10px rgba(0, 255, 255, 0.3);
        }
        
        .cyber-btn.success {
            border-color: var(--matrix-green);
            color: var(--matrix-green);
        }
        
        .cyber-btn.danger {
            border-color: var(--error-red);
            color: var(--error-red);
        }
        
        .cyber-panel {
            background: var(--terminal-gray);
            border: 1px solid var(--grid-lines);
        }
        
        .neon-text {
            text-shadow: 0 0 10px currentColor;
        }
        
        .modal-overlay {
            position: fixed;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: rgba(0, 0, 0, 0.8);
            display: flex;
            align-items: center;
            justify-content: center;
            z-index: 1000;
        }
        
        .modal-content {
            max-width: 500px;
            width: 90%;
            padding: 2rem;
        }
        
        .upload-zone {
            border: 2px dashed var(--grid-lines);
            padding: 3rem;
            text-align: center;
            transition: all 0.3s;
        }
        
        .upload-zone.drag-over {
            border-color: var(--cyber-cyan);
            background: rgba(0, 255, 255, 0.05);
        }
        
        @keyframes spin {
            to { transform: rotate(360deg); }
        }
        
        .spin {
            animation: spin 1s linear infinite;
        }
    </style>
</head>
<body>
    <script type="module">
        import init from './pkg/unic0rn_web_next.js';
        init();
    </script>
</body>
</html>
EOF
fi

echo "✅ Build complete! Serve with: cd unic0rn_web_next/dist && python3 -m http.server 8080"