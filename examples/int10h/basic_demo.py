#!/usr/bin/env python3
"""
Basic INT10H Graphics Demo
Shows how to use INT10H escape sequences for graphics in UN1C0RN
"""

import sys
import time
import base64

def enter_graphics_mode():
    """Enter INT10H graphics mode"""
    sys.stdout.write("\x1b[FF")
    sys.stdout.flush()

def exit_graphics_mode():
    """Exit INT10H graphics mode"""
    sys.stdout.write("\x1b[00")
    sys.stdout.flush()

def show_canvas():
    """Show the graphics canvas"""
    sys.stdout.write("\x1b[?10h")
    sys.stdout.flush()

def clear_canvas():
    """Clear the canvas"""
    sys.stdout.write("\x1b[10;CLR")
    sys.stdout.flush()

def blit(x, y, width, height, pixels):
    """Draw pixels at x,y position"""
    encoded = base64.b64encode(pixels).decode('ascii')
    sys.stdout.write(f"\x1b[10;BLIT;{x};{y};{width};{height};{encoded}")
    sys.stdout.flush()

def main():
    print("🦄 INT10H Basic Demo")
    
    # Enter graphics mode
    enter_graphics_mode()
    time.sleep(0.1)
    
    # Show canvas
    show_canvas()
    time.sleep(0.1)
    
    # Clear to black
    clear_canvas()
    
    # Draw a cyan rectangle
    width, height = 100, 50
    pixels = bytearray()
    for _ in range(width * height):
        pixels.extend([0, 255, 255])  # Cyan (RGB)
    
    blit(110, 100, width, height, bytes(pixels))
    
    # Keep showing for 5 seconds
    time.sleep(5)
    
    # Exit graphics mode
    exit_graphics_mode()
    print("✨ Demo complete!")

if __name__ == "__main__":
    main()