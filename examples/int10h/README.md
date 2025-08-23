# INT10H Graphics Examples

INT10H is a custom graphics protocol for UN1C0RN that allows WASI apps to draw graphics using escape sequences.

## Examples

- `basic_demo.py` - Simple rectangle drawing
- `unicorn_demo.py` - Animated unicorn logo
- `mode_320x240.py` - Demonstrates 320x240 @ 2x scaling

## Protocol

### Mode Control
- `\x1b[FF` - Enter graphics mode
- `\x1b[00` - Exit graphics mode
- `\x1b[?10h` - Show canvas
- `\x1b[?10l` - Hide canvas
- `\x1b[?10;4h` - Set 320x240 mode (2x scaling)

### Drawing
- `\x1b[10;CLR` - Clear canvas
- `\x1b[10;BLIT;x;y;w;h;base64data` - Draw pixels

## Running

Upload any Python example through the UN1C0RN web interface and click RUN!