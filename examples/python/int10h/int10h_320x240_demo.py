#!/usr/bin/env python3
"""
🦄 320x240 Scaled Mode Demo - Pixel Perfect V1B3C0R3!
"""

import sys
import time
import base64
import math

import unic0rn

@unic0rn.app(
    name="320x240 Scaled Demo",
    author="chooom",
    version="1.0.0",
    description="Test 320x240 mode with 2x scaling!",
    contact="v1b3c0r3@cyb3r.space"
)
def main():
    print("🦄 320x240 SCALED MODE TEST")
    print("=" * 50)
    print("Setting graphics mode to 320x240 @ 2x scale...")
    
    # Enter graphics mode
    sys.stdout.write("\x1b[FF")
    sys.stdout.flush()
    time.sleep(0.1)
    
    # Set 320x240 mode with 2x scaling
    sys.stdout.write("\x1b[?10;4h")
    sys.stdout.flush()
    time.sleep(0.1)
    
    # Show canvas
    sys.stdout.write("\x1b[?10h")
    sys.stdout.flush()
    time.sleep(0.1)
    
    # Clear canvas
    sys.stdout.write("\x1b[10;CLR")
    sys.stdout.flush()
    
    print("✨ Drawing at 320x240 (will appear 2x scaled)...")
    
    # Draw test patterns at 320x240 resolution
    # These will be automatically scaled 2x to fill 640x480
    
    # 1. Corner markers (10x10 squares in each corner)
    draw_corner_markers()
    
    # 2. Center cross
    draw_center_cross()
    
    # 3. Gradient test
    draw_gradient_test()
    
    # 4. Pixel grid test
    draw_pixel_grid()
    
    # 5. Text-like pattern
    draw_text_pattern()
    
    print("\n✅ 320x240 mode test complete!")
    print("Notice how pixels are 2x2 blocks - that's the scaling!")
    print("\nPress Enter to exit...")
    input()
    
    # Exit graphics mode
    sys.stdout.write("\x1b[00")
    sys.stdout.flush()

def blit_pixels(x, y, width, height, pixels):
    """Send pixel data - coordinates are in 320x240 space"""
    encoded = base64.b64encode(pixels).decode('ascii')
    sys.stdout.write(f"\x1b[10;BLIT;{x};{y};{width};{height};{encoded}")
    sys.stdout.flush()

def draw_corner_markers():
    """Draw 10x10 squares in each corner"""
    size = 10
    
    # Create red square for top-left
    red_pixels = bytes([255, 0, 0] * (size * size))
    blit_pixels(0, 0, size, size, red_pixels)
    
    # Green for top-right
    green_pixels = bytes([0, 255, 0] * (size * size))
    blit_pixels(310, 0, size, size, green_pixels)
    
    # Blue for bottom-left
    blue_pixels = bytes([0, 0, 255] * (size * size))
    blit_pixels(0, 230, size, size, blue_pixels)
    
    # Cyan for bottom-right
    cyan_pixels = bytes([0, 255, 255] * (size * size))
    blit_pixels(310, 230, size, size, cyan_pixels)
    
    print("📍 Corner markers drawn (10x10 at 320x240 = 20x20 displayed)")

def draw_center_cross():
    """Draw a cross at the center"""
    # Horizontal line (pink)
    h_pixels = bytes([255, 0, 127] * (40 * 2))
    blit_pixels(140, 119, 40, 2, h_pixels)
    
    # Vertical line (pink)
    v_pixels = bytes([255, 0, 127] * (2 * 40))
    blit_pixels(159, 100, 2, 40, v_pixels)
    
    print("➕ Center cross drawn")

def draw_gradient_test():
    """Draw a gradient to test color smoothness"""
    width = 160
    height = 40
    pixels = bytearray()
    
    for y in range(height):
        for x in range(width):
            # Horizontal gradient
            r = int((x / width) * 255)
            g = int((y / height) * 255)
            b = 128
            pixels.extend([r, g, b])
    
    blit_pixels(80, 20, width, height, bytes(pixels))
    print("🌈 Gradient test drawn (160x40 at 320x240)")

def draw_pixel_grid():
    """Draw a checkerboard pattern to show individual pixels"""
    size = 32
    pixels = bytearray()
    
    for y in range(size):
        for x in range(size):
            if (x + y) % 2 == 0:
                # White pixel
                pixels.extend([255, 255, 255])
            else:
                # Black pixel
                pixels.extend([0, 0, 0])
    
    blit_pixels(144, 80, size, size, bytes(pixels))
    print("🏁 Pixel grid drawn (32x32 checkerboard)")

def draw_text_pattern():
    """Draw a pattern that looks like pixelated text"""
    width = 100
    height = 20
    pixels = bytearray()
    
    # Simple "320" pattern
    pattern = [
        "███  ███   ███ ",
        "  █  █  █  █  █",
        "███  ███   █  █",
        "  █  █  █  █  █",
        "███  ███   ███ ",
    ]
    
    for y in range(height):
        pattern_y = y // 4
        if pattern_y < len(pattern):
            row = pattern[pattern_y]
            for x in range(width):
                pattern_x = x // 6
                if pattern_x < len(row) and row[pattern_x] == '█':
                    # Cyan text
                    pixels.extend([0, 255, 255])
                else:
                    # Dark background
                    pixels.extend([10, 10, 20])
        else:
            # Empty rows
            for x in range(width):
                pixels.extend([10, 10, 20])
    
    blit_pixels(110, 180, width, height, bytes(pixels))
    print("📝 Text pattern drawn")

if __name__ == "__main__":
    main()