#!/bin/bash

# Build the hello WASM app
echo "Building WASM app..."
cd /c0de/project/unic0rn_hello
cargo build --target wasm32-unknown-unknown --release

# Test upload via WebSocket
echo "Testing WebSocket upload..."
cd /c0de/project

# Create a simple test script that uploads the WASM
cat > test_ws.js << 'EOF'
const WebSocket = require('ws');
const fs = require('fs');
const cbor = require('cbor');

const ws = new WebSocket('ws://localhost:3030/ws');

ws.on('open', function open() {
  console.log('Connected to server');
  
  // Read the WASM file
  const wasm = fs.readFileSync('/c0de/project/unic0rn_hello/target/wasm32-unknown-unknown/release/unic0rn_hello.wasm');
  
  // Create metadata
  const meta = {
    uuid: require('crypto').randomUUID(),
    name: "Test WASM App",
    version: "1.0.0",
    author: "Test",
    description: "Test upload",
    created_at: new Date().toISOString(),
    updated_at: new Date().toISOString(),
    runtime: {
      memory_limit: "10MB",
      timeout_seconds: 300,
      capabilities: ["stdio"],
      auto_restart: false
    }
  };
  
  // Send AddApp message
  const msg = {
    AddApp: {
      meta: meta,
      wasm: Array.from(wasm)
    }
  };
  
  ws.send(cbor.encode(msg));
  console.log('Sent AddApp message');
});

ws.on('message', function message(data) {
  const msg = cbor.decode(data);
  console.log('Received:', JSON.stringify(msg, null, 2));
  
  if (msg.AppAdded) {
    console.log('App added successfully! UUID:', msg.AppAdded.uuid);
    
    // Now start the app
    const startMsg = {
      StartApp: {
        uuid: msg.AppAdded.uuid
      }
    };
    ws.send(cbor.encode(startMsg));
    console.log('Sent StartApp message');
    
    // Subscribe to output
    const subscribeMsg = {
      SubscribeToApp: {
        uuid: msg.AppAdded.uuid
      }
    };
    ws.send(cbor.encode(subscribeMsg));
    console.log('Subscribed to app output');
  }
  
  if (msg.StdioOutput) {
    const output = Buffer.from(msg.StdioOutput.data).toString();
    console.log('App output:', output);
  }
});

ws.on('error', console.error);
EOF

echo "Test script created. You can run it with Node.js if available."
echo ""
echo "Alternative: Use curl to test the server is running:"
curl -I http://localhost:3030 2>/dev/null || echo "Server not responding on HTTP"
echo ""
echo "WebSocket endpoint is at ws://localhost:3030/ws"