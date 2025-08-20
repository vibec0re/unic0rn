#!/bin/bash
# Test script to upload a Python file to Unic0rn

# Read the Python file
PYTHON_FILE="test_python_hello.py"
PYTHON_CONTENT=$(base64 -w0 < "$PYTHON_FILE")

# Create the CBOR message for AddPythonApp
# We need to send: {script_name: "test_python_hello.py", script_content: bytes}

# Use Python to create and send the CBOR message
python3 << 'EOF'
import websocket
import cbor2
import base64

# Read the Python script
with open("test_python_hello.py", "rb") as f:
    script_content = f.read()

# Create the message
message = {
    169: {  # AddPythonApp variant (tag 169)
        "script_name": "test_python_hello.py",
        "script_content": script_content
    }
}

# Connect to WebSocket
ws = websocket.WebSocket()
ws.connect("ws://localhost:3030/ws")

# Send the message
ws.send_binary(cbor2.dumps(message))

# Wait for response
response_data = ws.recv()
response = cbor2.loads(response_data)
print("Response:", response)

# List apps to see if it was added
list_msg = {165: None}  # ListApps
ws.send_binary(cbor2.dumps(list_msg))
apps_data = ws.recv()
apps = cbor2.loads(apps_data)
print("\nApps:", apps)

ws.close()
EOF