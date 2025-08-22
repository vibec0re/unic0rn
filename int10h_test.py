#!/usr/bin/env python3
"""
🦄 INT10H Graphics Test - Simple V1B3C0R3 PIXELS!
"""

import sys
import time
import base64
import math
import unic0rn

@unic0rn.app(
    name="INT10H Test",
    description="Simple INT10H graphics test",
    version="1.0.0",
    author="UNIC0RN"
)
def app():
    print("🦄 INT10H Graphics Test - V1B3C0R3 PIXELS!")
    print("=" * 50)
    
    # Enable graphics mode
    sys.stdout.write("\x1b[?10h")
    sys.stdout.flush()
    time.sleep(0.5)
    
    # Clear canvas
    sys.stdout.write("\x1b[10;CLR")
    sys.stdout.flush()
    time.sleep(0.5)
    
    # Draw a gradient
    print("🎨 Drawing V1B3C0R3 gradient...")
    width = 320
    height = 240
    pixels = bytearray()
    
    for y in range(height):
        for x in range(width):
            # Create gradient from cyber-pink to cyber-cyan
            r = int(255 * (1.0 - x / width))  # Pink fades out
            g = int(127 * (y / height))       # Green increases
            b = int(255 * (x / width))        # Cyan fades in
            
            pixels.extend([r, g, b])
    
    # Base64 encode and send BLIT command
    encoded = base64.b64encode(bytes(pixels)).decode('ascii')
    sys.stdout.write(f"\x1b[10;BLIT;160;120;{width};{height};{encoded}")
    sys.stdout.flush()
    
    time.sleep(3)
    
    # Clear and draw logo
    sys.stdout.write("\x1b[10;CLR")
    sys.stdout.flush()
    
    print("🦄 Drawing UNIC0RN logo...")
    width = 64
    height = 64
    pixels = bytearray()
    
    for y in range(height):
        for x in range(width):
            # Create circular gradient
            dx = x - 32
            dy = y - 32
            dist = math.sqrt(dx*dx + dy*dy)
            
            if dist < 30:
                # Inside the circle - make it glow
                intensity = 1.0 - (dist / 30.0)
                r = int(255 * intensity)  # Pink
                g = int(0)
                b = int(255 * intensity)  # Magenta
            else:
                # Outside - black
                r = g = b = 0
            
            pixels.extend([r, g, b])
    
    encoded = base64.b64encode(bytes(pixels)).decode('ascii')
    sys.stdout.write(f"\x1b[10;BLIT;288;208;{width};{height};{encoded}")
    sys.stdout.flush()
    
    print("\n✨ Demo complete! Graphics overlay active.")
    print("The app will exit in 5 seconds...")
    time.sleep(5)
    
    # Hide canvas before exit
    sys.stdout.write("\x1b[?10l")
    sys.stdout.flush()
    print("👋 Goodbye!")

# Run the app
app()