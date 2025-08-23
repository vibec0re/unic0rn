#!/usr/bin/env python3
"""Debug INT10H graphics protocol with small test image"""

import sys
import time
import base64

import unic0rn

@unic0rn.app(
    name="INT10H Debug",
    version="1.0.0",
    author="Test",
    description="Debug INT10H graphics"
)
def main():
    # Write plain text first
    print("Starting INT10H debug test...")
    sys.stdout.flush()
    time.sleep(0.5)
    
    # Enter graphics mode
    print("Entering graphics mode...")
    sys.stdout.write("\x1b[FF")
    sys.stdout.flush()
    time.sleep(0.5)
    
    # Show canvas
    print("Showing canvas...")
    sys.stdout.write("\x1b[?10h")
    sys.stdout.flush()
    time.sleep(0.5)
    
    # Clear canvas
    print("Clearing canvas...")
    sys.stdout.write("\x1b[10;CLR")
    sys.stdout.flush()
    time.sleep(0.5)
    
    # Draw a simple red square (10x10 pixels)
    print("Drawing red square...")
    width = 10
    height = 10
    
    # Create RGB888 data (all red pixels)
    pixels = []
    for y in range(height):
        for x in range(width):
            pixels.extend([255, 0, 0])  # Red pixel
    
    # Convert to bytes and base64
    pixel_bytes = bytes(pixels)
    encoded = base64.b64encode(pixel_bytes).decode('ascii')
    
    print(f"Pixel data: {len(pixel_bytes)} bytes")
    print(f"Base64 encoded: {len(encoded)} chars")
    print(f"First 50 chars of base64: {encoded[:50]}...")
    
    # Send BLIT command
    blit_cmd = f"\x1b[10;BLIT;100;100;{width};{height};{encoded}"
    print(f"Sending BLIT command ({len(blit_cmd)} chars total)...")
    sys.stdout.write(blit_cmd)
    sys.stdout.flush()
    time.sleep(1)
    
    # Exit graphics mode  
    print("Exiting graphics mode...")
    sys.stdout.write("\x1b[00")
    sys.stdout.flush()
    time.sleep(0.5)
    
    print("INT10H debug test complete!")

if __name__ == "__main__":
    main()