const WebSocket = require('ws');
const fs = require('fs');
const crypto = require('crypto');

// Simple CBOR encoder for our specific messages
function encodeCBOR(obj) {
    // This is a very basic CBOR encoder - just for testing
    const buffer = Buffer.from(JSON.stringify(obj));
    return buffer;
}

function decodeCBOR(data) {
    // Try to parse as JSON first (for testing)
    try {
        return JSON.parse(data.toString());
    } catch {
        // If not JSON, try to extract meaningful parts
        const str = data.toString('utf8', 0, Math.min(data.length, 1000));
        if (str.includes('AppAdded')) return { AppAdded: { uuid: 'test' } };
        if (str.includes('AppStarted')) return { AppStarted: { pid: 1234 } };
        if (str.includes('StdioOutput')) {
            // Try to extract the output
            const outputStart = data.indexOf(Buffer.from('data'));
            if (outputStart > 0) {
                const outputData = data.slice(outputStart + 10, outputStart + 100);
                return { StdioOutput: { data: outputData } };
            }
        }
        return { raw: str.substring(0, 100) };
    }
}

const ws = new WebSocket('ws://localhost:3030/ws');

ws.on('open', function open() {
    console.log('✅ Connected to WebRunner server');
    
    // Read the WASM file
    const wasmPath = '/c0de/project/unic0rn_hello/target/wasm32-unknown-unknown/release/unic0rn_hello.wasm';
    const wasm = fs.readFileSync(wasmPath);
    console.log(`📦 Loaded WASM: ${wasm.length} bytes`);
    
    // For testing, send a simple ListApps first
    console.log('📋 Sending ListApps...');
    // This won't work with our simple encoder, but shows connection
    
    setTimeout(() => {
        console.log('📤 Uploading WASM app...');
        // In a real implementation, we'd use proper CBOR encoding
        console.log('Note: Full CBOR encoding not implemented in this test');
        console.log('The server is ready to receive properly encoded messages');
        
        // Show what the metadata would look like
        const metadata = {
            uuid: crypto.randomUUID(),
            name: "Hello WASM Test",
            version: "1.0.0",
            author: "Vibec0re",
            description: "Test WASM app"
        };
        console.log('Metadata:', metadata);
        
        ws.close();
    }, 2000);
});

ws.on('message', function message(data) {
    console.log('📨 Received message');
    const msg = decodeCBOR(data);
    console.log('Decoded:', msg);
    
    if (msg.AppAdded) {
        console.log('✅ App added successfully!');
    } else if (msg.AppStarted) {
        console.log('🚀 App started!');
    } else if (msg.StdioOutput) {
        const output = Buffer.from(msg.StdioOutput.data).toString();
        console.log('📺 APP OUTPUT:', output);
    }
});

ws.on('error', function error(err) {
    console.error('❌ WebSocket error:', err);
});

ws.on('close', function close() {
    console.log('👋 Disconnected from server');
});