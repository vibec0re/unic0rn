#!/usr/bin/env python3
"""
🦄 V1B3C0R3 UNIC0RN LOGO - Premium INT10H Graphics Demo!
"""

import sys
import time
import base64
import math
import random

import unic0rn

@unic0rn.app(
    name="🦄 UNIC0RN V1B3C0R3",
    author="chooom",
    version="2.0.0",
    description="Premium animated UNIC0RN logo with cyber effects!",
    contact="v1b3c0r3@cyb3r.space"
)
def main():
    print("🦄 V1B3C0R3 UNIC0RN GRAPHICS ENGINE")
    print("=" * 50)
    print("💫 Initializing quantum pixel matrix...")
    time.sleep(0.5)
    
    # Enable graphics mode
    sys.stdout.write("\x1b[FF")  # Enter graphics mode
    sys.stdout.flush()
    time.sleep(0.1)
    
    sys.stdout.write("\x1b[?10h")  # Show canvas
    sys.stdout.flush()
    time.sleep(0.1)
    
    # Clear canvas to black
    sys.stdout.write("\x1b[10;CLR")
    sys.stdout.flush()
    time.sleep(0.1)
    
    print("🎨 Rendering V1B3C0R3 UNIC0RN...")
    
    # Animation loop
    for frame in range(60):  # 60 frames of animation
        t = frame * 0.1
        
        # Create the main unicorn logo with animation
        draw_animated_unicorn(t, frame)
        
        # Add cyber grid background
        if frame % 10 == 0:
            draw_cyber_grid(t)
        
        # Add particle effects
        if frame % 3 == 0:
            draw_particles(t, frame)
        
        time.sleep(0.05)  # ~20 FPS
    
    # Final static logo
    print("\n✨ Drawing final V1B3C0R3 masterpiece...")
    draw_final_logo()
    
    print("\n🦄 V1B3C0R3 COMPLETE! Press Enter to exit...")
    input()
    
    # Exit graphics mode
    sys.stdout.write("\x1b[00")
    sys.stdout.flush()
    print("👋 Bye!")

def blit_pixels(x, y, width, height, pixels):
    """Send pixel data to canvas"""
    encoded = base64.b64encode(pixels).decode('ascii')
    sys.stdout.write(f"\x1b[10;BLIT;{x};{y};{width};{height};{encoded}")
    sys.stdout.flush()

def draw_animated_unicorn(t, frame):
    """Draw animated unicorn horn with cyber effects"""
    # Horn dimensions
    horn_width = 120
    horn_height = 200
    
    pixels = bytearray()
    
    cx = horn_width // 2
    cy = horn_height - 20
    
    for y in range(horn_height):
        for x in range(horn_width):
            dx = x - cx
            dy = y - cy
            
            # Create horn shape (triangle/cone)
            horn_factor = 1.0 - (y / horn_height)
            max_width = horn_width * horn_factor * 0.5
            
            if abs(dx) < max_width and y < cy:
                # Inside the horn
                dist_from_center = abs(dx) / (max_width + 0.01)
                
                # Spiral pattern
                angle = math.atan2(dy, dx) + t
                spiral = math.sin(angle * 3 + y * 0.05 + t) * 0.5 + 0.5
                
                # Rainbow gradient with animation
                hue = (y / horn_height + t * 0.1) % 1.0
                
                # Convert HSV to RGB
                r, g, b = hsv_to_rgb(hue, 0.8, 0.9 * spiral)
                
                # Add glowing edges
                edge_glow = 1.0 - dist_from_center
                r = min(255, int(r * 255 * edge_glow))
                g = min(255, int(g * 255 * edge_glow))
                b = min(255, int(b * 255 * edge_glow))
                
                # Pulsing effect
                pulse = math.sin(t * 2) * 0.2 + 0.8
                r = int(r * pulse)
                g = int(g * pulse)
                b = int(b * pulse)
            else:
                # Background - subtle gradient
                bg_factor = math.sin(x * 0.02 + y * 0.02 + t) * 0.1
                r = int(10 + bg_factor * 20)
                g = int(10 + bg_factor * 10)
                b = int(20 + bg_factor * 30)
            
            pixels.extend([r, g, b])
    
    # Draw the horn
    blit_pixels(260, 140, horn_width, horn_height, bytes(pixels))
    
    # Add glowing base/head
    draw_unicorn_head(t, frame)

def draw_unicorn_head(t, frame):
    """Draw stylized unicorn head with glow"""
    width = 180
    height = 120
    pixels = bytearray()
    
    cx = width // 2
    cy = height // 2
    
    for y in range(height):
        for x in range(width):
            dx = x - cx
            dy = y - cy
            
            # Create elliptical head shape
            norm_x = dx / (width * 0.4)
            norm_y = dy / (height * 0.4)
            dist = math.sqrt(norm_x**2 + norm_y**2)
            
            if dist < 1.0:
                # Inside the head - glowing effect
                intensity = 1.0 - dist
                
                # Cyber pink/purple gradient
                r = int(255 * intensity * (0.7 + 0.3 * math.sin(t)))
                g = int(127 * intensity * 0.3)
                b = int(255 * intensity * (0.8 + 0.2 * math.cos(t)))
                
                # Add some noise
                noise = random.random() * 0.1
                r = min(255, int(r * (1 + noise)))
                b = min(255, int(b * (1 + noise)))
            else:
                # Glow around head
                glow_dist = dist - 1.0
                if glow_dist < 0.3:
                    glow = (0.3 - glow_dist) / 0.3
                    r = int(255 * glow * 0.2)
                    g = int(0)
                    b = int(255 * glow * 0.3)
                else:
                    r = g = b = 0
            
            pixels.extend([r, g, b])
    
    blit_pixels(230, 320, width, height, bytes(pixels))

def draw_cyber_grid(t):
    """Draw animated cyber grid lines"""
    width = 640
    height = 40
    pixels = bytearray()
    
    for y in range(height):
        for x in range(width):
            # Horizontal grid lines
            if y % 10 == 0:
                intensity = math.sin(x * 0.01 + t) * 0.5 + 0.5
                r = 0
                g = int(255 * intensity * 0.3)
                b = int(255 * intensity * 0.5)
            else:
                r = g = b = 0
            
            pixels.extend([r, g, b])
    
    # Draw at top and bottom
    blit_pixels(0, 0, width, height, bytes(pixels))
    blit_pixels(0, 440, width, height, bytes(pixels))

def draw_particles(t, frame):
    """Draw floating cyber particles"""
    num_particles = 20
    
    for i in range(num_particles):
        # Pseudo-random position based on frame and particle index
        random.seed(i * 1337 + frame // 10)
        
        x = random.randint(0, 620)
        y = int((random.random() * 480 + frame * 5) % 480)
        
        size = random.randint(3, 8)
        pixels = bytearray()
        
        # Particle color - cyan to pink gradient
        hue = random.random()
        
        for py in range(size):
            for px in range(size):
                # Distance from center
                dx = px - size // 2
                dy = py - size // 2
                dist = math.sqrt(dx*dx + dy*dy)
                
                if dist < size / 2:
                    intensity = 1.0 - (dist / (size / 2))
                    
                    if hue < 0.5:
                        # Cyan particle
                        r = 0
                        g = int(255 * intensity)
                        b = int(255 * intensity)
                    else:
                        # Pink particle
                        r = int(255 * intensity)
                        g = int(127 * intensity * 0.3)
                        b = int(255 * intensity * 0.7)
                else:
                    r = g = b = 0
                
                pixels.extend([r, g, b])
        
        blit_pixels(x, y, size, size, bytes(pixels))

def draw_final_logo():
    """Draw the final static V1B3C0R3 logo"""
    # Clear canvas first
    sys.stdout.write("\x1b[10;CLR")
    sys.stdout.flush()
    time.sleep(0.1)
    
    # Draw large "V1B3C0R3" text with gradient
    draw_v1b3c0r3_text()
    
    # Draw enhanced unicorn
    draw_final_unicorn()
    
    # Add finishing touches
    draw_glow_effects()

def draw_v1b3c0r3_text():
    """Draw stylized V1B3C0R3 text"""
    text_width = 400
    text_height = 60
    pixels = bytearray()
    
    # Simple bitmap font for V1B3C0R3 (simplified)
    for y in range(text_height):
        for x in range(text_width):
            # Create gradient text effect
            text_zone = x > 50 and x < 350 and y > 10 and y < 50
            
            if text_zone and ((x % 40 < 30 and y % 20 < 15) or (x % 60 == 0)):
                # Text pixels with rainbow gradient
                hue = x / text_width
                r, g, b = hsv_to_rgb(hue, 1.0, 1.0)
                r = int(r * 255)
                g = int(g * 255)
                b = int(b * 255)
            else:
                # Background with subtle pattern
                pattern = math.sin(x * 0.05) * math.cos(y * 0.05) * 0.1
                r = int(10 + pattern * 20)
                g = int(10 + pattern * 10)
                b = int(20 + pattern * 30)
            
            pixels.extend([r, g, b])
    
    blit_pixels(120, 50, text_width, text_height, bytes(pixels))

def draw_final_unicorn():
    """Draw the final enhanced unicorn"""
    # Main horn with premium gradient
    horn_width = 160
    horn_height = 240
    pixels = bytearray()
    
    cx = horn_width // 2
    cy = horn_height - 30
    
    for y in range(horn_height):
        for x in range(horn_width):
            dx = x - cx
            dy = y - cy
            
            # Enhanced horn shape
            horn_factor = 1.0 - (y / horn_height)
            max_width = horn_width * horn_factor * 0.6
            
            if abs(dx) < max_width and y < cy:
                # Premium gradient with multiple colors
                height_factor = y / horn_height
                
                # Create shimmering effect
                shimmer = math.sin(y * 0.1 + abs(dx) * 0.05) * 0.3 + 0.7
                
                # Multi-color gradient
                if height_factor < 0.33:
                    # Top - cyan
                    r = int(0 * shimmer)
                    g = int(255 * shimmer)
                    b = int(255 * shimmer)
                elif height_factor < 0.66:
                    # Middle - purple
                    r = int(200 * shimmer)
                    g = int(0 * shimmer)
                    b = int(255 * shimmer)
                else:
                    # Bottom - pink
                    r = int(255 * shimmer)
                    g = int(20 * shimmer)
                    b = int(147 * shimmer)
                
                # Edge highlighting
                edge_dist = abs(dx) / (max_width + 0.01)
                edge_glow = 1.0 - edge_dist
                r = min(255, int(r + edge_glow * 50))
                g = min(255, int(g + edge_glow * 50))
                b = min(255, int(b + edge_glow * 50))
            else:
                r = g = b = 0
            
            pixels.extend([r, g, b])
    
    blit_pixels(240, 150, horn_width, horn_height, bytes(pixels))

def draw_glow_effects():
    """Add final glow and particle effects"""
    # Draw glowing orbs around the logo
    for i in range(5):
        angle = (i / 5) * math.pi * 2
        x = int(320 + math.cos(angle) * 200)
        y = int(240 + math.sin(angle) * 150)
        
        draw_glowing_orb(x, y, 30, i)

def draw_glowing_orb(cx, cy, size, seed):
    """Draw a glowing orb effect"""
    pixels = bytearray()
    
    random.seed(seed * 42)
    hue = random.random()
    
    for y in range(size):
        for x in range(size):
            dx = x - size // 2
            dy = y - size // 2
            dist = math.sqrt(dx*dx + dy*dy)
            
            if dist < size / 2:
                intensity = 1.0 - (dist / (size / 2))
                intensity = intensity ** 2  # Stronger falloff
                
                r, g, b = hsv_to_rgb(hue, 0.8, intensity)
                r = int(r * 255)
                g = int(g * 255)
                b = int(b * 255)
            else:
                r = g = b = 0
            
            pixels.extend([r, g, b])
    
    blit_pixels(cx - size // 2, cy - size // 2, size, size, bytes(pixels))

def hsv_to_rgb(h, s, v):
    """Convert HSV to RGB color space"""
    c = v * s
    x = c * (1 - abs((h * 6) % 2 - 1))
    m = v - c
    
    if h < 1/6:
        r, g, b = c, x, 0
    elif h < 2/6:
        r, g, b = x, c, 0
    elif h < 3/6:
        r, g, b = 0, c, x
    elif h < 4/6:
        r, g, b = 0, x, c
    elif h < 5/6:
        r, g, b = x, 0, c
    else:
        r, g, b = c, 0, x
    
    return r + m, g + m, b + m

if __name__ == "__main__":
    main()