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
    
    // INFINITE ANIMATION LOOP - ULTRA PREMIUM MODE!!!
    loop {
        state.update();
        
        // MULTI-LAYER EFFECTS - TOTAL OVERDRIVE!!!
        match state.frame % 100 {
            0..=10 => {
                draw_plasma_effect(&state);
                draw_glitch_overlay(&state);
            }
            11..=20 => {
                draw_matrix_rain(&state);
                draw_lightning_bolts(&state);
            }
            21..=30 => {
                draw_cyber_tunnel(&state);
                draw_rotating_stars(&state);
            }
            31..=40 => {
                draw_unicorn_logo(&state);
                draw_rainbow_waves(&state);
            }
            41..=50 => {
                draw_fire_effect(&state);
                draw_particles(&state);
            }
            51..=60 => {
                draw_mandelbrot_zoom(&state);
                draw_glitch_overlay(&state);
            }
            61..=70 => {
                draw_starfield_warp(&state);
                draw_lightning_bolts(&state);
            }
            71..=80 => {
                draw_neon_grid(&state);
                draw_floating_cubes(&state);
            }
            81..=90 => {
                draw_dna_helix(&state);
                draw_energy_orbs(&state);
            }
            _ => {
                draw_final_screen();
                draw_rainbow_waves(&state);
            }
        }
        
        // PARTICLE STORM EVERY FRAME!!!
        draw_particles(&state);
        
        // THROTTLED TO 2 FPS - MINIMAL BANDWIDTH!
        sleep_ms(500);
        
        // Show status every 300 frames
        if state.frame % 300 == 0 {
            println!("🔥 FRAME {} - V1B3C0R3 QUANTUM RENDERING ACTIVE!", state.frame);
        }
    }
    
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

// ULTRA PREMIUM EFFECTS!!!

fn draw_glitch_overlay(state: &AnimState) {
    // Random glitch bars
    for _ in 0..5 {
        let y = ((state.time * 100.0) as u32 * 7919) % 240;
        let height = 2 + (state.frame * 13) % 8;
        let mut pixels = vec![0u8; 320 * height as usize * 3];
        
        for i in 0..pixels.len() / 3 {
            let glitch = ((state.frame + i as u32) * 65537) % 256;
            pixels[i*3] = glitch as u8;
            pixels[i*3+1] = (glitch / 2) as u8;
            pixels[i*3+2] = (glitch * 2) as u8;
        }
        
        Int10h::blit(0, y, 320, height, &pixels);
    }
}

fn draw_lightning_bolts(state: &AnimState) {
    for bolt in 0..3 {
        let start_x = 50 + bolt * 100;
        let mut x = start_x;
        let mut y = 0u32;
        
        while y < 240 {
            let branch = ((state.frame + y + bolt * 1000) * 65537) % 20;
            x = (x as i32 + branch as i32 - 10).max(0).min(319) as u32;
            
            let mut pixels = vec![255u8; 6 * 3];
            Int10h::blit(x, y, 2, 3, &pixels);
            
            y += 5;
        }
    }
}

fn draw_rainbow_waves(state: &AnimState) {
    let wave_height = 30;
    for y in 0..wave_height {
        let mut pixels = Vec::with_capacity(320 * 3);
        for x in 0..320 {
            let wave = ((x as f32 * 0.05 + state.time) * 2.0).sin();
            let intensity = ((y as f32 / wave_height as f32 + wave) * 0.5 + 0.5).min(1.0);
            let hue = (x as f32 / 320.0 + state.time * 0.1) % 1.0;
            let color = RGB::from_hsv(hue, 1.0, intensity);
            pixels.extend_from_slice(&color.to_bytes());
        }
        let wave_y = (120.0 + (state.time * 2.0).sin() * 50.0) as u32 + y;
        if wave_y < 240 {
            Int10h::blit(0, wave_y, 320, 1, &pixels);
        }
    }
}

fn draw_fire_effect(state: &AnimState) {
    let width = 80;
    let height = 60;
    let mut pixels = Vec::with_capacity(width * height * 3);
    
    for y in 0..height {
        for x in 0..width {
            let fx = x as f32 / width as f32;
            let fy = (height - y) as f32 / height as f32; // Fire rises
            
            let noise = ((fx * 10.0 + state.time * 3.0).sin() 
                        + (fy * 5.0 - state.time * 2.0).sin()) * 0.5;
            let intensity = (fy * fy + noise * 0.3).min(1.0).max(0.0);
            
            let r = (255.0 * intensity) as u8;
            let g = (200.0 * intensity * intensity) as u8;
            let b = (50.0 * intensity * intensity * intensity) as u8;
            
            pixels.extend_from_slice(&[r, g, b]);
        }
    }
    
    Int10h::blit(120, 150, width as u32, height as u32, &pixels);
}

fn draw_mandelbrot_zoom(state: &AnimState) {
    let width = 160;
    let height = 120;
    let zoom = (state.time * 0.1).exp();
    let mut pixels = Vec::with_capacity(width * height * 3);
    
    for y in 0..height {
        for x in 0..width {
            let cx = (x as f32 - width as f32 / 2.0) / (width as f32 * zoom) - 0.7;
            let cy = (y as f32 - height as f32 / 2.0) / (height as f32 * zoom);
            
            let mut zx = 0.0;
            let mut zy = 0.0;
            let mut iter = 0;
            
            while zx * zx + zy * zy < 4.0 && iter < 20 {
                let tmp = zx * zx - zy * zy + cx;
                zy = 2.0 * zx * zy + cy;
                zx = tmp;
                iter += 1;
            }
            
            let color = if iter == 20 {
                RGB::new(0, 0, 0)
            } else {
                let hue = (iter as f32 / 20.0 + state.time * 0.05) % 1.0;
                RGB::from_hsv(hue, 1.0, 1.0)
            };
            
            pixels.extend_from_slice(&color.to_bytes());
        }
    }
    
    Int10h::blit(80, 60, width as u32, height as u32, &pixels);
}

fn draw_starfield_warp(state: &AnimState) {
    let num_stars = 100;
    let center_x = 160.0;
    let center_y = 120.0;
    
    for i in 0..num_stars {
        let angle = i as f32 * 3.14159 * 2.0 / num_stars as f32;
        let speed = (state.time * 2.0 + i as f32 * 0.1) % 10.0;
        let distance = speed * speed * 5.0;
        
        let x = (center_x + angle.cos() * distance) as u32;
        let y = (center_y + angle.sin() * distance) as u32;
        
        if x < 320 && y < 240 {
            let brightness = (255.0 * (1.0 - speed / 10.0)) as u8;
            let pixels = [brightness, brightness, 255];
            Int10h::blit(x, y, 1, 1, &pixels);
            
            // Trail effect
            for trail in 1..5 {
                let tx = (center_x + angle.cos() * (distance - trail as f32 * 2.0)) as u32;
                let ty = (center_y + angle.sin() * (distance - trail as f32 * 2.0)) as u32;
                if tx < 320 && ty < 240 {
                    let tb = (brightness as f32 * (1.0 - trail as f32 / 5.0)) as u8;
                    let trail_pixels = [tb / 2, tb / 2, tb];
                    Int10h::blit(tx, ty, 1, 1, &trail_pixels);
                }
            }
        }
    }
}

fn draw_neon_grid(state: &AnimState) {
    // Perspective grid
    let horizon = 100;
    let grid_size = 20;
    
    for z in 0..20 {
        let depth = (z as f32 + (state.time * 2.0) % 1.0) / 20.0;
        let y = (horizon as f32 + depth * 140.0) as u32;
        
        if y < 240 {
            let width = (320.0 * (1.0 + depth * 2.0)) as u32;
            let x_offset = (160 - width / 2) as u32;
            
            let mut pixels = Vec::with_capacity(width as usize * 3);
            for x in 0..width {
                let is_line = x % grid_size == 0;
                let color = if is_line {
                    RGB::new(0, 255, 255)
                } else {
                    RGB::new(0, 50, 50)
                };
                pixels.extend_from_slice(&color.to_bytes());
            }
            
            if x_offset < 320 {
                Int10h::blit(x_offset, y, width.min(320 - x_offset), 1, &pixels);
            }
        }
    }
}

fn draw_rotating_stars(state: &AnimState) {
    for i in 0..50 {
        let angle = state.time + i as f32 * 0.5;
        let radius = 50.0 + (i as f32 * 2.0).sin() * 30.0;
        let x = (160.0 + angle.cos() * radius) as u32;
        let y = (120.0 + angle.sin() * radius) as u32;
        
        if x < 320 && y < 240 {
            let sparkle = ((state.time * 10.0 + i as f32).sin() * 0.5 + 0.5) * 255.0;
            let pixels = [sparkle as u8, sparkle as u8, 255];
            Int10h::blit(x, y, 2, 2, &[pixels[0], pixels[1], pixels[2], pixels[0], pixels[1], pixels[2], pixels[0], pixels[1], pixels[2], pixels[0], pixels[1], pixels[2]]);
        }
    }
}

fn draw_floating_cubes(state: &AnimState) {
    for cube in 0..8 {
        let phase = cube as f32 * 0.8 + state.time;
        let x = (160.0 + (phase * 1.3).sin() * 100.0) as u32;
        let y = (120.0 + (phase * 0.7).cos() * 80.0) as u32;
        let size = (10.0 + (phase * 2.0).sin() * 5.0) as u32;
        
        if x < 310 && y < 230 {
            let mut pixels = Vec::with_capacity((size * size * 3) as usize);
            let hue = (cube as f32 / 8.0 + state.time * 0.1) % 1.0;
            let color = RGB::from_hsv(hue, 1.0, 1.0);
            
            for _ in 0..size*size {
                pixels.extend_from_slice(&color.to_bytes());
            }
            
            Int10h::blit(x, y, size, size, &pixels);
        }
    }
}

fn draw_dna_helix(state: &AnimState) {
    let center_x = 160;
    let height = 200;
    
    for y in 0..height {
        let phase = y as f32 * 0.1 + state.time * 2.0;
        let x1 = (center_x as f32 + phase.sin() * 40.0) as u32;
        let x2 = (center_x as f32 - phase.sin() * 40.0) as u32;
        
        let depth = (phase.cos() + 1.0) / 2.0;
        let color1 = RGB::new((255.0 * depth) as u8, 0, 255);
        let color2 = RGB::new(0, (255.0 * depth) as u8, 255);
        
        if x1 < 320 && y + 20 < 240 {
            Int10h::blit(x1, y + 20, 4, 4, &[
                color1.r, color1.g, color1.b, color1.r, color1.g, color1.b, color1.r, color1.g, color1.b, color1.r, color1.g, color1.b,
                color1.r, color1.g, color1.b, color1.r, color1.g, color1.b, color1.r, color1.g, color1.b, color1.r, color1.g, color1.b,
                color1.r, color1.g, color1.b, color1.r, color1.g, color1.b, color1.r, color1.g, color1.b, color1.r, color1.g, color1.b,
                color1.r, color1.g, color1.b, color1.r, color1.g, color1.b, color1.r, color1.g, color1.b, color1.r, color1.g, color1.b,
            ]);
        }
        
        if x2 < 320 && y + 20 < 240 {
            Int10h::blit(x2, y + 20, 4, 4, &[
                color2.r, color2.g, color2.b, color2.r, color2.g, color2.b, color2.r, color2.g, color2.b, color2.r, color2.g, color2.b,
                color2.r, color2.g, color2.b, color2.r, color2.g, color2.b, color2.r, color2.g, color2.b, color2.r, color2.g, color2.b,
                color2.r, color2.g, color2.b, color2.r, color2.g, color2.b, color2.r, color2.g, color2.b, color2.r, color2.g, color2.b,
                color2.r, color2.g, color2.b, color2.r, color2.g, color2.b, color2.r, color2.g, color2.b, color2.r, color2.g, color2.b,
            ]);
        }
        
        // Connect strands
        if y % 10 == 0 && depth > 0.5 {
            let width = ((x1 as i32 - x2 as i32).abs()) as u32;
            let start_x = x1.min(x2);
            if start_x + width < 320 && y + 20 < 240 {
                let mut connection = Vec::with_capacity(width as usize * 3);
                for _ in 0..width {
                    connection.extend_from_slice(&[100, 100, 255]);
                }
                Int10h::blit(start_x, y + 20, width, 1, &connection);
            }
        }
    }
}

fn draw_energy_orbs(state: &AnimState) {
    for orb in 0..12 {
        let orbit_radius = 60.0 + (orb as f32 * 10.0);
        let angle = state.time * (1.0 + orb as f32 * 0.1) + orb as f32;
        let x = (160.0 + angle.cos() * orbit_radius) as u32;
        let y = (120.0 + angle.sin() * orbit_radius * 0.5) as u32;
        
        let size = 15;
        if x > size/2 && x < 320 - size/2 && y > size/2 && y < 240 - size/2 {
            let mut pixels = Vec::with_capacity((size * size * 3) as usize);
            let hue = (orb as f32 / 12.0 + state.time * 0.05) % 1.0;
            
            for py in 0..size {
                for px in 0..size {
                    let dx = px as i32 - size as i32 / 2;
                    let dy = py as i32 - size as i32 / 2;
                    let dist = ((dx * dx + dy * dy) as f32).sqrt();
                    
                    let intensity = if dist < size as f32 / 2.0 {
                        let pulse = (state.time * 5.0 + orb as f32).sin() * 0.2 + 0.8;
                        (1.0 - dist / (size as f32 / 2.0)) * pulse
                    } else {
                        0.0
                    };
                    
                    let color = RGB::from_hsv(hue, 0.8, intensity);
                    pixels.extend_from_slice(&color.to_bytes());
                }
            }
            
            Int10h::blit(x - size/2, y - size/2, size as u32, size as u32, &pixels);
        }
    }
}

#[no_mangle]
pub extern "C" fn _start() {
    main();
}