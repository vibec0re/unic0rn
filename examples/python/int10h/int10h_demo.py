#!/usr/bin/env python3
"""
🦄 INT10H Graphics Demo - V1B3C0R3 PIXELS!
Shows how to use escape sequences to draw graphics in terminal
"""

import sys
import time
import base64
import math

# Required for Unic0rn runner
import unic0rn

@unic0rn.app(
    name="INT10H Graphics Demo",
    description="V1B3C0R3 pixel graphics demo using INT10H protocol",
    version="1.0.0",
    author="UNIC0RN"
)
def app():
    def clear_canvas():
    """Clear the canvas to black"""
    sys.stdout.write("\x1b[10;CLR")
    sys.stdout.flush()

    def show_canvas():
    """Enable INT10H graphics mode"""
    sys.stdout.write("\x1b[?10h")
    sys.stdout.flush()

    def hide_canvas():
    """Disable INT10H graphics mode"""
    sys.stdout.write("\x1b[?10l")
    sys.stdout.flush()

    def blit_pixels(x, y, width, height, pixels):
    """
    Draw pixels at x,y position
    pixels should be RGB888 bytes (3 bytes per pixel)
    """
    # Base64 encode the pixel data
    encoded = base64.b64encode(pixels).decode('ascii')
    # Send BLIT command
    sys.stdout.write(f"\x1b[10;BLIT;{x};{y};{width};{height};{encoded}")
    sys.stdout.flush()

    def draw_gradient():
    """Draw a cyberpunk gradient"""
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
    
    blit_pixels(160, 120, width, height, bytes(pixels))

    def draw_plasma():
    """Draw animated plasma effect"""
    print("🌊 Drawing plasma effect...")
    
    width = 160
    height = 120
    t = 0
    
    for frame in range(60):  # 60 frames of animation
        pixels = bytearray()
        t += 0.1
        
        for y in range(height):
            for x in range(width):
                # Plasma formula
                v1 = math.sin(x / 16.0 + t)
                v2 = math.sin((x + y) / 8.0)
                v3 = math.sin(math.sqrt((x - 80)**2 + (y - 60)**2) / 8.0 + t)
                v = (v1 + v2 + v3) / 3.0
                
                # Map to V1B3C0R3 colors
                if v > 0.5:
                    r = int(255 * abs(v))  # Cyber pink
                    g = 0
                    b = int(127 * abs(v))
                elif v > 0:
                    r = 0
                    g = int(255 * abs(v))  # Matrix green
                    b = int(127 * abs(v))
                else:
                    r = 0
                    g = int(255 * abs(v))
                    b = int(255 * abs(v))  # Cyber cyan
                
                pixels.extend([r, g, b])
        
        blit_pixels(240, 180, width, height, bytes(pixels))
        time.sleep(0.05)  # ~20 FPS

    def draw_matrix_rain():
    """Draw matrix-style falling characters"""
    print("💚 Drawing matrix rain...")
    
    width = 640
    height = 480
    
    # Create black background
    pixels = bytearray([0, 0, 0] * width * height)
    
    # Draw vertical lines of green
    for x in range(0, width, 20):
        length = min(height, int(200 + 100 * math.sin(x / 50.0)))
        for y in range(length):
            idx = (y * width + x) * 3
            brightness = int(255 * (1.0 - y / length))
            pixels[idx] = 0           # R
            pixels[idx + 1] = brightness  # G
            pixels[idx + 2] = brightness // 4  # B
    
    blit_pixels(0, 0, width, height, bytes(pixels))

    def draw_logo():
    """Draw a simple UNIC0RN logo"""
    print("🦄 Drawing UNIC0RN logo...")
    
    # Simple 32x32 pixel art unicorn (just a square with gradient for demo)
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
    
    blit_pixels(288, 208, width, height, bytes(pixels))

    # Main execution
    print("🦄 INT10H Graphics Demo - V1B3C0R3 PIXELS!")
    print("=" * 50)
    
    # Enable graphics mode
    show_canvas()
    time.sleep(0.5)
    
    # Clear canvas
    clear_canvas()
    time.sleep(0.5)
    
    # Demo sequence
    draw_gradient()
    time.sleep(2)
    
    clear_canvas()
    draw_matrix_rain()
    time.sleep(2)
    
    clear_canvas()
    draw_logo()
    time.sleep(2)
    
    clear_canvas()
    draw_plasma()
    
    # Keep graphics visible
    print("\n✨ Demo complete! Graphics overlay active.")
    print("Press Ctrl+C to exit...")
    
    try:
        while True:
            time.sleep(0.1)
    except KeyboardInterrupt:
        print("\n👋 Exiting...")
        hide_canvas()
        sys.exit(0)

    # Run the demo
    app()