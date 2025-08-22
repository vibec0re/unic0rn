//! 🦄 V1B3C0R3 Graphics Demo - Pure Rust INT10H!

use unic0rn_sdk::*;
use base64::{Engine, engine::general_purpose::STANDARD};

// INT10H Graphics API
struct Int10h;

impl Int10h {
    /// Enter graphics mode
    fn enter_graphics_mode() {
        print!("\x1b[FF");
    }
    
    /// Exit graphics mode
    fn exit_graphics_mode() {
        print!("\x1b[00");
    }
    
    /// Show canvas
    fn show_canvas() {
        print!("\x1b[?10h");
    }
    
    /// Hide canvas
    fn hide_canvas() {
        print!("\x1b[?10l");
    }
    
    /// Set 320x240 mode with 2x scaling
    fn set_mode_320x240() {
        print!("\x1b[?10;4h");
    }
    
    /// Clear canvas
    fn clear() {
        print!("\x1b[10;CLR");
    }
    
    /// Draw pixels at x,y position
    fn blit(x: u32, y: u32, width: u32, height: u32, pixels: &[u8]) {
        let encoded = STANDARD.encode(pixels);
        print!("\x1b[10;BLIT;{};{};{};{};{}", x, y, width, height, encoded);
    }
}

// Color helpers
#[derive(Clone, Copy)]
struct RGB {
    r: u8,
    g: u8,
    b: u8,
}

impl RGB {
    const fn new(r: u8, g: u8, b: u8) -> Self {
        RGB { r, g, b }
    }
    
    fn to_bytes(&self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }
    
    fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let c = v * s;
        let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
        let m = v - c;
        
        let (r, g, b) = if h < 1.0/6.0 {
            (c, x, 0.0)
        } else if h < 2.0/6.0 {
            (x, c, 0.0)
        } else if h < 3.0/6.0 {
            (0.0, c, x)
        } else if h < 4.0/6.0 {
            (0.0, x, c)
        } else if h < 5.0/6.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        
        RGB::new(
            ((r + m) * 255.0) as u8,
            ((g + m) * 255.0) as u8,
            ((b + m) * 255.0) as u8,
        )
    }
}

// V1B3C0R3 Colors
const CYBER_PINK: RGB = RGB::new(255, 0, 127);
const CYBER_CYAN: RGB = RGB::new(0, 255, 255);
const MATRIX_GREEN: RGB = RGB::new(0, 255, 65);
const NEON_PURPLE: RGB = RGB::new(157, 0, 255);
const VOID_BLACK: RGB = RGB::new(10, 10, 10);

// Animation state
struct AnimState {
    frame: u32,
    time: f32,
}

impl AnimState {
    fn new() -> Self {
        AnimState { frame: 0, time: 0.0 }
    }
    
    fn update(&mut self) {
        self.frame += 1;
        self.time = self.frame as f32 * 0.1;
    }
}

fn main() {
    println!("🦄 V1B3C0R3 GRAPHICS ENGINE - RUST EDITION");
    println!("{}", "=".repeat(50));
    println!("💫 Initializing quantum pixel matrix...");
    
    // Enter graphics mode
    Int10h::enter_graphics_mode();
    sleep_ms(100);
    
    // Set 320x240 mode for pixel art
    Int10h::set_mode_320x240();
    sleep_ms(100);
    
    // Show canvas
    Int10h::show_canvas();
    sleep_ms(100);
    
    // Clear to black
    Int10h::clear();
    
    println!("🎨 Rendering V1B3C0R3 effects...");
    
    let mut state = AnimState::new();
    
    // Animation loop
    for _ in 0..120 {  // 120 frames (~6 seconds at 20fps)
        state.update();
        
        // Draw different effects based on frame
        match state.frame % 40 {
            0..=10 => draw_plasma_effect(&state),
            11..=20 => draw_matrix_rain(&state),
            21..=30 => draw_cyber_tunnel(&state),
            _ => draw_unicorn_logo(&state),
        }
        
        // Draw particles every 3 frames
        if state.frame % 3 == 0 {
            draw_particles(&state);
        }
        
        sleep_ms(50); // ~20 FPS
    }
    
    // Draw final logo
    println!("\n✨ Drawing final V1B3C0R3 masterpiece...");
    draw_final_screen();
    
    println!("\n🦄 RUST GRAPHICS COMPLETE!");
    println!("Press Enter to exit...");
    wait_for_input();
    
    // Exit graphics mode
    Int10h::exit_graphics_mode();
}

fn draw_plasma_effect(state: &AnimState) {
    let width = 80;
    let height = 60;
    let mut pixels = Vec::with_capacity(width * height * 3);
    
    for y in 0..height {
        for x in 0..width {
            let fx = x as f32 / width as f32;
            let fy = y as f32 / height as f32;
            
            // Plasma math
            let v1 = (fx * 10.0 + state.time).sin();
            let v2 = (fy * 10.0 + state.time * 1.3).sin();
            let v3 = ((fx - 0.5).powi(2) + (fy - 0.5).powi(2)).sqrt() * 20.0;
            let v4 = (v3 + state.time * 2.0).sin();
            
            let v = (v1 + v2 + v4) / 3.0;
            let hue = (v * 0.5 + 0.5 + state.time * 0.1) % 1.0;
            
            let color = RGB::from_hsv(hue, 0.8, 0.9);
            pixels.extend_from_slice(&color.to_bytes());
        }
    }
    
    Int10h::blit(120, 90, width as u32, height as u32, &pixels);
}

fn draw_matrix_rain(state: &AnimState) {
    let height = 10;
    
    // Draw multiple rain columns
    for col in (0..320).step_by(8) {
        let fall_pos = ((state.time * 50.0 + col as f32 * 7.13).sin() * 120.0 + 120.0) as u32;
        
        let mut pixels = Vec::with_capacity(8 * height * 3);
        
        for y in 0..height {
            for _x in 0..8 {
                let intensity = 1.0 - (y as f32 / height as f32);
                let brightness = (intensity * 255.0) as u8;
                
                // Matrix green with fade
                let color = RGB::new(0, brightness, brightness / 4);
                pixels.extend_from_slice(&color.to_bytes());
            }
        }
        
        if fall_pos < 230 {
            Int10h::blit(col as u32, fall_pos, 8, height as u32, &pixels);
        }
    }
}

fn draw_cyber_tunnel(state: &AnimState) {
    let center_x = 160;
    let center_y = 120;
    
    // Draw concentric rings
    for ring in 0..8 {
        let radius = 10 + ring * 15;
        let segments = 16 + ring * 4;
        
        for seg in 0..segments {
            let angle = (seg as f32 / segments as f32) * core::f32::consts::PI * 2.0 + state.time;
            let x = (center_x as f32 + angle.cos() * radius as f32) as u32;
            let y = (center_y as f32 + angle.sin() * radius as f32) as u32;
            
            // Alternating colors
            let color = if (ring + seg) % 2 == 0 {
                CYBER_CYAN
            } else {
                CYBER_PINK
            };
            
            let mut pixels = [0u8; 12]; // 2x2 pixel
            for i in 0..4 {
                pixels[i*3..i*3+3].copy_from_slice(&color.to_bytes());
            }
            
            if x < 318 && y < 238 {
                Int10h::blit(x, y, 2, 2, &pixels);
            }
        }
    }
}

fn draw_unicorn_logo(state: &AnimState) {
    let horn_width = 60;
    let horn_height = 100;
    let mut pixels = Vec::with_capacity(horn_width * horn_height * 3);
    
    let cx = horn_width / 2;
    let cy = horn_height - 10;
    
    for y in 0..horn_height {
        for x in 0..horn_width {
            let dx = x as i32 - cx as i32;
            let _dy = y as i32 - cy as i32;
            
            // Create horn shape
            let horn_factor = 1.0 - (y as f32 / horn_height as f32);
            let max_width = (horn_width as f32 * horn_factor * 0.5) as i32;
            
            if dx.abs() < max_width && y < cy {
                // Inside the horn - rainbow gradient
                let height_factor = y as f32 / horn_height as f32;
                let shimmer = (y as f32 * 0.1 + dx.abs() as f32 * 0.05 + state.time).sin() * 0.3 + 0.7;
                
                let color = if height_factor < 0.33 {
                    // Top - cyan
                    RGB::new(0, (255.0 * shimmer) as u8, (255.0 * shimmer) as u8)
                } else if height_factor < 0.66 {
                    // Middle - purple
                    RGB::new((200.0 * shimmer) as u8, 0, (255.0 * shimmer) as u8)
                } else {
                    // Bottom - pink
                    RGB::new((255.0 * shimmer) as u8, (20.0 * shimmer) as u8, (147.0 * shimmer) as u8)
                };
                
                pixels.extend_from_slice(&color.to_bytes());
            } else {
                // Background
                pixels.extend_from_slice(&VOID_BLACK.to_bytes());
            }
        }
    }
    
    Int10h::blit(130, 70, horn_width as u32, horn_height as u32, &pixels);
}

fn draw_particles(state: &AnimState) {
    // Use frame as seed for pseudo-random positions
    let seed = state.frame * 1337;
    
    for i in 0..10 {
        let x = ((seed + i * 42) % 320) as u32;
        let y = ((seed / 3 + i * 31) % 240) as u32;
        let size = 3;
        
        let mut pixels = Vec::with_capacity(size * size * 3);
        
        // Choose color based on particle index
        let color = match i % 3 {
            0 => CYBER_CYAN,
            1 => CYBER_PINK,
            _ => MATRIX_GREEN,
        };
        
        for _ in 0..size*size {
            pixels.extend_from_slice(&color.to_bytes());
        }
        
        Int10h::blit(x, y, size as u32, size as u32, &pixels);
    }
}

fn draw_final_screen() {
    Int10h::clear();
    
    // Draw "V1B3C0R3" text pattern
    draw_text_v1b3c0r3();
    
    // Draw large unicorn
    draw_final_unicorn();
    
    // Add glow effects
    draw_glow_orbs();
}

fn draw_text_v1b3c0r3() {
    // Simple bitmap text "V1B3"
    let text_width = 80;
    let text_height = 20;
    let mut pixels = Vec::with_capacity(text_width * text_height * 3);
    
    // Create simple letter patterns
    for y in 0..text_height {
        for x in 0..text_width {
            // Simple pattern - every 10 pixels draw a "letter"
            let is_text = (x % 10 < 7) && (y % 10 < 7) && ((x / 10 + y / 10) % 2 == 0);
            
            let color = if is_text {
                // Rainbow gradient
                RGB::from_hsv(x as f32 / text_width as f32, 1.0, 1.0)
            } else {
                VOID_BLACK
            };
            
            pixels.extend_from_slice(&color.to_bytes());
        }
    }
    
    Int10h::blit(120, 20, text_width as u32, text_height as u32, &pixels);
}

fn draw_final_unicorn() {
    let width = 100;
    let height = 120;
    let mut pixels = Vec::with_capacity(width * height * 3);
    
    for y in 0..height {
        for x in 0..width {
            let dx = x as i32 - 50;
            let dy = y as i32 - 60;
            let dist = ((dx * dx + dy * dy) as f32).sqrt();
            
            let color = if dist < 40.0 {
                // Inside unicorn head - gradient
                let intensity = 1.0 - (dist / 40.0);
                RGB::new(
                    (255.0 * intensity) as u8,
                    (127.0 * intensity * 0.3) as u8,
                    (255.0 * intensity * 0.8) as u8,
                )
            } else if dist < 50.0 {
                // Glow
                let glow = (50.0 - dist) / 10.0;
                RGB::new(
                    (255.0 * glow * 0.2) as u8,
                    0,
                    (255.0 * glow * 0.3) as u8,
                )
            } else {
                VOID_BLACK
            };
            
            pixels.extend_from_slice(&color.to_bytes());
        }
    }
    
    Int10h::blit(110, 80, width as u32, height as u32, &pixels);
}

fn draw_glow_orbs() {
    // Draw glowing orbs around the logo
    let positions = [
        (50, 100),
        (270, 100),
        (160, 40),
        (100, 180),
        (220, 180),
    ];
    
    for (i, &(x, y)) in positions.iter().enumerate() {
        let size = 20;
        let mut pixels = Vec::with_capacity(size * size * 3);
        
        let hue = (i as f32 / 5.0) % 1.0;
        
        for py in 0..size {
            for px in 0..size {
                let dx = px as i32 - size as i32 / 2;
                let dy = py as i32 - size as i32 / 2;
                let dist = ((dx * dx + dy * dy) as f32).sqrt();
                
                let color = if dist < size as f32 / 2.0 {
                    let intensity = 1.0 - (dist / (size as f32 / 2.0));
                    RGB::from_hsv(hue, 0.8, intensity)
                } else {
                    VOID_BLACK
                };
                
                pixels.extend_from_slice(&color.to_bytes());
            }
        }
        
        Int10h::blit(x, y, size as u32, size as u32, &pixels);
    }
}

// Helper functions for timing
fn sleep_ms(ms: u32) {
    // In WASI, we'd use actual sleep
    // For now, busy wait (not ideal but works)
    for _ in 0..ms * 1000 {
        // Busy wait
    }
}

fn wait_for_input() {
    // In real WASI app, would read from stdin
    // For demo, just wait a bit
    sleep_ms(5000);
}

#[no_mangle]
pub extern "C" fn _start() {
    main();
}