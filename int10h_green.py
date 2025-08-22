#!/usr/bin/env python3
"""INT10H green square test"""

import sys
import time
import base64

import unic0rn

@unic0rn.app(
    name="INT10H Green",
    version="1.0.0", 
    author="Test",
    description="Green square INT10H test"
)
def main():
    print("Starting GREEN square test...")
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
    
    # Draw a green square (20x20 pixels)
    print("Drawing GREEN square...")
    width = 20
    height = 20
    
    # Create RGB888 data (all green pixels)
    pixels = []
    for y in range(height):
        for x in range(width):
            pixels.extend([0, 255, 0])  # Green pixel
    
    # Convert to bytes and base64
    pixel_bytes = bytes(pixels)
    encoded = base64.b64encode(pixel_bytes).decode('ascii')
    
    print(f"Green pixel data: {len(pixel_bytes)} bytes")
    
    # Send BLIT command - draw at different position
    blit_cmd = f"\x1b[10;BLIT;200;200;{width};{height};{encoded}"
    print(f"Sending GREEN BLIT command...")
    sys.stdout.write(blit_cmd)
    sys.stdout.flush()
    
    # Keep running for a while
    print("Green square drawn! Keeping canvas active...")
    time.sleep(30)
    
    # Exit graphics mode  
    print("Exiting graphics mode...")
    sys.stdout.write("\x1b[00")
    sys.stdout.flush()
    
    print("GREEN test complete!")

if __name__ == "__main__":
    main()