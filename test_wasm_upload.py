#!/usr/bin/env python
import asyncio
import websockets
import cbor2
import uuid
from datetime import datetime
import sys

async def test_upload():
    uri = "ws://localhost:3030/ws"
    
    async with websockets.connect(uri) as websocket:
        print("Connected to server!")
        
        # Read the WASM file
        with open("/c0de/project/unic0rn_hello/target/wasm32-unknown-unknown/release/unic0rn_hello.wasm", "rb") as f:
            wasm_bytes = f.read()
        
        print(f"Loaded WASM file: {len(wasm_bytes)} bytes")
        
        # Create metadata
        app_uuid = str(uuid.uuid4())
        metadata = {
            "uuid": app_uuid,
            "name": "Hello WASM Test",
            "version": "1.0.0",
            "author": "Vibec0re",
            "description": "Test WASM app with stdout",
            "created_at": datetime.utcnow().isoformat() + "Z",
            "updated_at": datetime.utcnow().isoformat() + "Z",
            "runtime": {
                "memory_limit": "10MB",
                "timeout_seconds": 300,
                "capabilities": ["stdio"],
                "auto_restart": False
            }
        }
        
        # Send AddApp message
        add_msg = {
            "AddApp": {
                "meta": metadata,
                "wasm": list(wasm_bytes)
            }
        }
        
        await websocket.send(cbor2.dumps(add_msg))
        print("Sent AddApp message")
        
        # Listen for responses
        while True:
            try:
                response = await asyncio.wait_for(websocket.recv(), timeout=5.0)
                msg = cbor2.loads(response)
                
                if "AppAdded" in msg:
                    app_uuid = msg["AppAdded"]["uuid"]
                    print(f"App added! UUID: {app_uuid}")
                    
                    # Start the app
                    start_msg = {"StartApp": {"uuid": app_uuid}}
                    await websocket.send(cbor2.dumps(start_msg))
                    print("Sent StartApp message")
                    
                    # Subscribe to output
                    sub_msg = {"SubscribeToApp": {"uuid": app_uuid}}
                    await websocket.send(cbor2.dumps(sub_msg))
                    print("Subscribed to app output")
                    
                elif "AppStarted" in msg:
                    print(f"App started! PID: {msg['AppStarted']['pid']}")
                    
                elif "StdioOutput" in msg:
                    output = bytes(msg["StdioOutput"]["data"]).decode('utf-8', errors='replace')
                    print(f"APP OUTPUT: {output}", end='')
                    
                elif "Error" in msg:
                    print(f"Error: {msg['Error']}")
                    
                else:
                    print(f"Received: {msg}")
                    
            except asyncio.TimeoutError:
                print("Timeout - no more messages")
                break
            except Exception as e:
                print(f"Error: {e}")
                break

if __name__ == "__main__":
    asyncio.run(test_upload())