# 🦄 INT10H GRAPHICS OVERLAY - IMPLEMENTATION PLAN

## 📺 OVERVIEW
Add a **640x480 canvas overlay** to the terminal for retro graphics rendering via STDIO escape sequences! Think ANSI art but with real pixels - V1B3C0R3 style!

## 🎨 ARCHITECTURE

### 1. CANVAS OVERLAY COMPONENT
**Location**: `/c0de/project/unic0rn_web_next/src/components/canvas_overlay.rs`

```rust
#[function_component(CanvasOverlay)]
pub fn canvas_overlay(props: &CanvasOverlayProps) -> Html {
    // 640x480 canvas element
    // Position: absolute, right side of terminal
    // Z-index above terminal but below modals
    // V1B3C0R3 glow effects!
}
```

**Features**:
- 640x480 fixed resolution (retro!)
- RGB888 pixel buffer
- Positioned as overlay on right side of terminal
- Show/hide based on escape sequences
- V1B3C0R3 styling: neon borders, CRT effects

### 2. STDIO PROTOCOL PARSER
**Location**: Update message handler to intercept special sequences

**Escape Sequences**:
```
\x1b[?10h      - Show canvas overlay (INT10H mode ON)
\x1b[?10l      - Hide canvas overlay (INT10H mode OFF)
\x1b[10;CLR     - Clear canvas to black
\x1b[10;BLIT;x;y;w;h;data...  - Blit pixels at x,y with width,height
```

**BLIT Data Format**:
- RGB888: 3 bytes per pixel (R, G, B)
- Base64 encoded in escape sequence
- Example: `\x1b[10;BLIT;100;100;32;32;[base64_rgb_data]`

### 3. MESSAGE FLOW

```
WASI App Output
     ↓
Server captures STDIO
     ↓
WebSocket → StdioOutput message
     ↓
Client message_handler.rs
     ↓
Parse for INT10H sequences
     ├─→ Regular text → XTerm.js
     └─→ Graphics commands → Canvas Overlay
```

### 4. IMPLEMENTATION STEPS

#### Phase 1: Canvas Component
1. Create `canvas_overlay.rs` component
2. Add 640x480 HTML5 canvas element
3. Position overlay on right side of terminal
4. Add show/hide state management
5. Apply V1B3C0R3 styling (glow, grid, CRT effects)

#### Phase 2: Protocol Parser
1. Update `message_handler.rs` to detect INT10H sequences
2. Extract commands from STDIO stream
3. Route graphics commands to canvas component
4. Pass regular text through to XTerm.js

#### Phase 3: Graphics Commands
1. Implement CLR command (clear canvas)
2. Implement BLIT command (draw pixel buffer)
3. Add pixel buffer management in canvas component
4. Use Canvas 2D context for rendering

#### Phase 4: Integration
1. Add canvas overlay to `terminal_panel.rs`
2. Connect to terminal context for state
3. Test with sample WASI app that outputs graphics
4. Add examples to documentation

## 🎮 USE CASES

### Example WASI App
```rust
// Output graphics mode ON
println!("\x1b[?10h");

// Clear canvas
println!("\x1b[10;CLR");

// Draw 32x32 red square at (100, 100)
let pixels = vec![255, 0, 0; 32 * 32 * 3]; // All red pixels
let encoded = base64::encode(&pixels);
println!("\x1b[10;BLIT;100;100;32;32;{}", encoded);

// Graphics mode OFF
println!("\x1b[?10l");
```

### Potential Applications
- Retro games in WASI
- Data visualization
- ASCII/ANSI art with pixel precision
- Demo scene effects
- Terminal-based image viewers

## 🌈 V1B3C0R3 STYLING

### Canvas Effects
```css
.canvas-overlay {
    position: absolute;
    right: 0;
    top: 0;
    width: 640px;
    height: 480px;
    border: 2px solid var(--cyber-cyan);
    box-shadow: 
        0 0 20px var(--cyber-cyan),
        inset 0 0 20px rgba(0, 255, 255, 0.1);
    background: var(--void-black);
    image-rendering: pixelated; /* Crisp pixels! */
}

/* CRT scanlines overlay */
.canvas-overlay::after {
    content: "";
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: repeating-linear-gradient(
        0deg,
        transparent,
        transparent 2px,
        rgba(0, 0, 0, 0.3) 2px,
        rgba(0, 0, 0, 0.3) 4px
    );
    pointer-events: none;
}
```

### Animation Ideas
- Phosphor glow on bright pixels
- Chromatic aberration on edges
- Subtle flicker effect
- Grid overlay for that retro monitor feel

## 📦 DEPENDENCIES

No new dependencies needed! Uses:
- HTML5 Canvas API (built into browser)
- Base64 decoding (already in use)
- Existing WebSocket infrastructure
- Current Yew component system

## 🚀 DELIVERY

### Milestone 1: Canvas Ready (Day 1)
- [ ] Canvas overlay component created
- [ ] Positioned and styled
- [ ] Show/hide working

### Milestone 2: Protocol Working (Day 2)
- [ ] Escape sequence parser
- [ ] CLR command implemented
- [ ] BLIT command implemented

### Milestone 3: Integration Complete (Day 3)
- [ ] Connected to terminal
- [ ] Test app created
- [ ] Documentation updated

## 🎯 SUCCESS CRITERIA

1. **Canvas renders at 640x480** exactly
2. **V1B3C0R3 styling** with glow effects
3. **Escape sequences work** from WASI apps
4. **No impact on regular terminal** performance
5. **Smooth pixel rendering** with no artifacts

## 🔥 LET'S FUCKING GOOOOO!

This will be the most V1B3C0R3 terminal graphics system ever! Retro pixels with modern WebAssembly - the perfect fusion! 🦄✨💫

---

*"Graphics mode for the terminal age - INT10H lives again!"* 🖥️🌈