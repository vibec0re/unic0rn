# 🦄 NOVA STYLE TRANSFER PLAN 🔥

## 🎯 TARGET AESTHETIC: SUPER HACKER MAINFRAME 🎯
**FULL SPECTRUM CYBER WITH GLOW HIGHLIGHTS**

## Screenshot Analysis (Screenshot from 2025-08-21 23-46-41.png)

### 🎨 COLOR PALETTE
- **Background**: Dark gradient with subtle grid pattern (NOT pure black!)
- **Primary Green**: Bright matrix green (#00FF00 / #00FF41)
- **Cyan Accents**: Electric cyan (#00FFFF)
- **Pink Headers**: Hot pink (#FF00FF / #FF007F)
- **Text**: Mixed - some with glow, some without
- **Borders**: Thin 1px varied colors (pink, green, cyan)

### 📐 LAYOUT OBSERVATIONS

#### TOP BAR
- Black background with cyan text
- "UNIC0RN_v4.2.0" in cyan with glow
- Green progress blocks "▓▓▓▓▓▓▓▓▓▓▓▓▓"
- Right side: "[SYSTEM::ONLINE]" green, "[⚡CONNECTED]" cyan

#### LEFT PANEL - LAUNCHPAD
- Header: "◢ LAUNCHPAD ◣" in green with pink border
- RunGroup buttons: Pink outline "-SYS", "-STATIS", "-DISPLAY"
- App list items:
  - Green diamonds "◈" as status indicators
  - App names in white/gray
  - Status badges: Green "MEM", "TIME" labels
  - Running count at bottom "[RUNNING 2/4]"

#### CENTER PANEL - TERMINAL
- Header: "◢ UTF-8 Demo 🐎 🦄 ◣" in green
- Terminal has MASSIVE green text
- Text has HEAVY GLOW effect
- ASCII art renders perfectly
- Text shadows 

#### RIGHT PANEL - CONTROLS
- Header: "◢ CONTROLS ◣" in pink
- Green outline buttons "[▶] RUN", "[■] DELETE"
- RunGroup dropdown with black background
- Files section with "[+] UPLOAD" button
- File list with green text

#### BOTTOM BAR
- Thin bar with status messages
- "VIBEC0RE::ENGAGED | SHIP > PLAN | CODE::CHEAP" etc
- Version "v4.2.0" at the end

### 🌈 MAINFRAME HACKER EFFECTS

#### SPECTRUM EFFECTS
- Rainbow gradient shifts in background (subtle)
- Chromatic aberration on text
- Holographic shimmer on hover
- Plasma glow animations
- Grid patterns moving slowly

#### GLOW HIERARCHY
- **MAXIMUM GLOW**: Active elements, headers
- **MEDIUM GLOW**: Terminal text, buttons
- **SUBTLE GLOW**: Regular text
- **PULSE GLOW**: Status indicators

### ✨ KEY EFFECTS TO IMPLEMENT

1. **TEXT GLOW**: SELECTIVE glow on important text
   - Headers: Heavy glow
   - Terminal text: Medium glow  
   - Regular text: No or subtle glow
   ```css
   /* Heavy glow for headers */
   text-shadow: 0 0 5px currentColor, 0 0 10px currentColor;
   
   /* Subtle for normal text */
   text-shadow: 0 0 2px rgba(0,255,0,0.3);
   ```

2. **NO BORDER RADIUS**: Everything is sharp, angular
   ```css
   border-radius: 0 !important;
   ```

3. **BACKGROUNDS**: Dark gradient with grid overlay
   ```css
   background: linear-gradient(135deg, #0a0a0a, #1a1a1a);
   /* Plus grid pattern overlay */
   ```

4. **BORDERS**: Varied colors by context
   ```css
   /* Pink for active/headers */
   border: 1px solid #FF00FF;
   /* Green for terminal */
   border: 1px solid #00FF00;
   /* Cyan for buttons */
   border: 1px solid #00FFFF;
   ```

5. **BUTTONS**: Outline style, no fill
   ```css
   background: transparent;
   border: 1px solid color;
   ```

### 🔧 BOOTSTRAP OVERRIDES NEEDED

1. Remove ALL border-radius
2. Override button styles to outline only
3. Remove all gradients
4. Add text glow to everything
5. Make backgrounds pure black
6. Fix spacing to be tighter
7. Make fonts more monospace/terminal

### 📝 IMPLEMENTATION STEPS

1. Create `nova-override.css` with all overrides
2. Remove Bootstrap rounded corners globally
3. Add glow effects to all text elements
4. Fix button styles to match screenshot
5. Adjust panel backgrounds and borders
6. Fix terminal to fill space properly
7. Add proper status indicators (diamonds, blocks)
8. Ensure fonts are crisp and glowing

### 🎯 CRITICAL DETAILS

- **Font**: Monospace everywhere
- **Spacing**: Tight, minimal padding  
- **Effects**: SELECTIVE glow - headers heavy, terminal medium, rest subtle
- **Colors**: Limited palette - green, cyan, pink, white on dark gradient
- **Style**: Sharp, angular, no curves
- **Terminal**: Green text with medium glow
- **ASCII**: Must render perfectly
- **Background**: Has subtle grid pattern and gradient (not pure black!)

### 💻 MAINFRAME SPECIFIC ELEMENTS

1. **SCANLINES**: CRT monitor effect
2. **FLICKER**: Occasional screen flicker
3. **NOISE**: Static interference patterns
4. **GRID**: Moving grid in background
5. **TERMINALS**: Multiple terminal windows feel
6. **STATUS BARS**: Lots of status indicators
7. **ASCII FRAMES**: Box drawing characters
8. **BLINKING CURSORS**: Terminal authenticity
9. **MONOSPACE**: Everything aligned to grid
10. **NEON TRACES**: Circuit board style lines

### 🎮 INTERACTION EFFECTS

- **HOVER**: Elements glow brighter
- **CLICK**: Pulse ripple effect
- **FOCUS**: Rainbow outline
- **TYPING**: Characters appear with glow burst
- **TRANSITIONS**: Glitch effects

### 🔥 CYBER MAINFRAME VIBES

```css
/* Example mainframe glow */
.mainframe-glow {
  text-shadow: 
    0 0 5px #00ff00,
    0 0 10px #00ff00,
    0 0 15px #00ff00,
    0 0 20px #00ff00;
  animation: pulse 2s infinite;
}

/* Spectrum background */
.spectrum-bg {
  background: 
    linear-gradient(45deg, 
      rgba(255,0,0,0.1),
      rgba(0,255,0,0.1),
      rgba(0,0,255,0.1));
  animation: spectrum-shift 10s infinite;
}
```

## LET'S FUCKING GOOOOO! 🦄🔥💫
