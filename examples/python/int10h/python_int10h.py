#!/usr/bin/env python3
"""
🦄 INT10H Graphics UNIC0RN App - V1B3C0R3 PIXELS!
"""

import sys
import time
import base64
import math

import unic0rn

@unic0rn.app(
    name="INT10H Graphics",
    author="v1b3c0r3",
    version="1.0.0",
    description="640x480 pixel canvas with V1B3C0R3 effects!",
    contact="chooom@cyb3r.space"
)
def main():
    print("🦄 INT10H Graphics System - V1B3C0R3!")
    print("=" * 50)
    print("Commands:")
    print("  1 - Gradient demo")
    print("  2 - Matrix rain")
    print("  3 - Plasma effect")
    print("  4 - UNIC0RN logo")
    print("  5 - Clear canvas")
    print("  0 - Exit")
    print("=" * 50)
    
    # Enable graphics mode
    show_canvas()
    clear_canvas()
    
    try:
        while True:
            choice = input("\n🎨 Choice [1-5, 0=exit]: ").strip()
            
            if choice == "0":
                print("👋 Exiting...")
                hide_canvas()
                break
            elif choice == "1":
                draw_gradient()
            elif choice == "2":
                draw_matrix_rain()
            elif choice == "3":
                draw_plasma()
            elif choice == "4":
                draw_logo()
            elif choice == "5":
                clear_canvas()
                print("✨ Canvas cleared!")
            else:
                print("❌ Invalid choice!")
                
    except KeyboardInterrupt:
        print("\n👋 Bye!")
        hide_canvas()
        sys.exit(0)
    except EOFError:
        print("\n👋 Bye!")
        hide_canvas()
        sys.exit(0)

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
    """Draw pixels at x,y position"""
    encoded = base64.b64encode(pixels).decode('ascii')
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
            # Gradient from cyber-pink to cyber-cyan
            r = int(255 * (1.0 - x / width))
            g = int(127 * (y / height))
            b = int(255 * (x / width))
            pixels.extend([r, g, b])
    
    blit_pixels(160, 120, width, height, bytes(pixels))
    print("✅ Gradient rendered!")

def draw_matrix_rain():
    """Draw matrix-style falling characters"""
    print("💚 Drawing matrix rain...")
    
    width = 640
    height = 480
    pixels = bytearray([0, 0, 0] * width * height)
    
    # Draw vertical lines of green
    for x in range(0, width, 20):
        length = min(height, int(200 + 100 * math.sin(x / 50.0)))
        for y in range(length):
            idx = (y * width + x) * 3
            brightness = int(255 * (1.0 - y / length))
            pixels[idx] = 0
            pixels[idx + 1] = brightness
            pixels[idx + 2] = brightness // 4
    
    blit_pixels(0, 0, width, height, bytes(pixels))
    print("✅ Matrix rain active!")

def draw_plasma():
    """Draw animated plasma effect"""
    print("🌊 Drawing plasma effect (press Enter to stop)...")
    
    width = 160
    height = 120
    t = 0
    
    import select
    import termios
    import tty
    
    # Save terminal settings
    old_settings = termios.tcgetattr(sys.stdin)
    
    try:
        # Set terminal to raw mode
        tty.setraw(sys.stdin.fileno())
        
        for frame in range(300):  # Max 300 frames
            pixels = bytearray()
            t += 0.1
            
            for y in range(height):
                for x in range(width):
                    v1 = math.sin(x / 16.0 + t)
                    v2 = math.sin((x + y) / 8.0)
                    v3 = math.sin(math.sqrt((x - 80)**2 + (y - 60)**2) / 8.0 + t)
                    v = (v1 + v2 + v3) / 3.0
                    
                    if v > 0.5:
                        r = int(255 * abs(v))
                        g = 0
                        b = int(127 * abs(v))
                    elif v > 0:
                        r = 0
                        g = int(255 * abs(v))
                        b = int(127 * abs(v))
                    else:
                        r = 0
                        g = int(255 * abs(v))
                        b = int(255 * abs(v))
                    
                    pixels.extend([r, g, b])
            
            blit_pixels(240, 180, width, height, bytes(pixels))
            
            # Check if key pressed
            if select.select([sys.stdin], [], [], 0)[0]:
                break
                
            time.sleep(0.05)
    finally:
        # Restore terminal settings
        termios.tcsetattr(sys.stdin, termios.TCSADRAIN, old_settings)
    
    print("\n✅ Plasma effect complete!")

def draw_logo():
    """Draw a simple UNIC0RN logo"""
    print("🦄 Drawing UNIC0RN logo...")
    
    width = 64
    height = 64
    pixels = bytearray()
    
    for y in range(height):
        for x in range(width):
            dx = x - 32
            dy = y - 32
            dist = math.sqrt(dx*dx + dy*dy)
            
            if dist < 30:
                intensity = 1.0 - (dist / 30.0)
                r = int(255 * intensity)
                g = int(0)
                b = int(255 * intensity)
            else:
                r = g = b = 0
            
            pixels.extend([r, g, b])
    
    blit_pixels(288, 208, width, height, bytes(pixels))
    print("✅ UNIC0RN logo displayed!")

if __name__ == "__main__":
    main()