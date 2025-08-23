# UTF-8 & Cyber Font Enhancement Plan 🦄

## UTF-8 Support
- Ensure proper UTF-8 encoding throughout the pipeline
- WebSocket already sends raw bytes
- xterm.js supports UTF-8 by default
- Need to verify Python REPL handles UTF-8 correctly

## Cyber Font Options
### Programming Fonts with Ligatures
- **Fira Code** - Clean programming font with ligatures
- **Cascadia Code** - Microsoft's terminal font with ligatures  
- **Victor Mono** - Cool italics for comments
- **JetBrains Mono** - Already included but can enhance

### Technical/Cyber Fonts
- **Hack** - Designed for source code
- **Source Code Pro** - Adobe's monospace
- **IBM Plex Mono** - IBM's technical font
- **Iosevka** - Narrow and technical looking

## Visual Enhancements
### Terminal Effects
- Glowing text effects with CSS
- Matrix-style rain characters
- Scanlines or CRT effects
- Neon color themes
- ASCII art borders

### Color Themes
- Enhanced cyber-cyan (#00FFFF)
- Matrix green (#00FF41)
- Neon purple (#FF00FF)
- Warning amber (#FFA500)
- Terminal phosphor glow

## Implementation Notes
- Add font selection in UI settings
- Import fonts via CDN or bundle
- CSS animations for glow/pulse effects
- Consider performance impact of effects