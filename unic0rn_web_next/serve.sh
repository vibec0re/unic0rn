#!/bin/bash

echo "🦄 Starting UNIC0RN WebUI server on port 8080..."
echo "📂 Serving from dist/ directory"
echo "🌐 Open http://localhost:8080 in your browser"
echo ""

# Check if python3 is available
if command -v python3 &> /dev/null; then
    cd dist && python3 -m http.server 8080
# Check if python is available
elif command -v python &> /dev/null; then
    cd dist && python -m http.server 8080
# Check if Node.js is available  
elif command -v npx &> /dev/null; then
    npx http-server dist -p 8080
# Use busybox if available
elif command -v busybox &> /dev/null; then
    cd dist && busybox httpd -f -p 8080
else
    echo "❌ No suitable HTTP server found!"
    echo "Please install Python, Node.js, or busybox"
    echo "Or use any static file server to serve the dist/ directory"
fi