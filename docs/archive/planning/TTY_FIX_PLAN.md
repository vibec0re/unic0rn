# TTY Fix Plan for Python Shell 🐍

## Problem
`python_shell.py` doesn't get TTY auto-attached because the current detection only looks for:
- Files containing "repl"  
- Files containing "interactive"

But NOT:
- Files containing "shell"
- Files using `code.interact()` or `code.InteractiveConsole()`

## Current Detection Logic
In `websocket.rs`:
```rust
let is_interactive = app.metadata.script_name
    .as_ref()
    .map(|name| name.contains("repl") || name.contains("interactive"))
    .unwrap_or(false);
```

## Solution Options

### Option 1: Quick Fix - Add "shell" to detection
```rust
.map(|name| {
    name.contains("repl") || 
    name.contains("interactive") || 
    name.contains("shell")
})
```

### Option 2: Better - Detect by Python code patterns
Check Python source for:
- `code.interact()`
- `code.InteractiveConsole`
- `input()` calls
- `sys.stdin.readline()`

### Option 3: Best - Add metadata field
Add `interactive: bool` to unic0rn decorator:
```python
@unic0rn.app(
    name="Python Shell",
    interactive=True,  # <-- NEW!
    ...
)
```

## Implementation Steps

### Quick Fix (5 min):
1. Update `websocket.rs` to detect "shell" in filename
2. Test with `python_shell.py`

### Full Fix (30 min):
1. Update Python manifest extraction to detect interactive patterns
2. Add `interactive` field to AppMetadata
3. Use this field instead of filename heuristics
4. Update all interactive Python apps to use new field

## Files to Change

### Quick Fix:
- `unic0rn_server/src/websocket.rs` (4 locations)

### Full Fix:
- `unic0rn_data/src/lib.rs` - Add `interactive` field
- `unic0rn_server/src/runner.rs` - Detect interactive patterns
- `unic0rn_server/src/websocket.rs` - Use new field
- Python apps - Add `interactive=True` to decorator

## Testing
1. Upload `python_shell.py`
2. Verify TTY auto-attaches
3. Test typing and output
4. Test other REPL apps still work

## Why This Matters
- Better UX - no manual TTY attachment needed
- Works with any interactive Python app name
- Future-proof for new interactive apps