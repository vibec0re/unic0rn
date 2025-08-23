# 📋 V1 -> V2 COMPLETE CHECKLIST

## 🔍 ALWAYS CHECK BACK WITH _web/ !!!

### ✅ PORTED
- [x] Basic layout (3 panels)
- [x] WebSocket CBOR connection
- [x] RunGroups (after fixes!)
- [x] TTY attach/detach buttons
- [x] TTY input event handling (after fixes!)
- [x] StdioOutput handling (after fixes!)
- [x] UPDATE button (after fixes!)
- [x] File list display
- [x] XTerm.js initialization

### ❌ NOT YET PORTED FROM V1

#### Terminal Features
- [ ] **Special keys handler** - onKey for arrows, F-keys, etc
  ```js
  term.onKey((event) => {
      const specialKeys = {
          'ArrowUp': '\x1b[A',
          'ArrowDown': '\x1b[B',
          // ... etc
      };
  ```
- [ ] **FitAddon** - Terminal auto-resize
  ```js
  const fitAddon = new FitAddon.FitAddon();
  term.loadAddon(fitAddon);
  ```
- [ ] **ClearTerminal message** - Msg::ClearTerminal handler
- [ ] **Terminal buffer** - tty_buffer for output before terminal ready

#### UI Components  
- [ ] **Error modal** - render_error_dialog()
- [ ] **Uploading spinner** - render_uploading_spinner()
- [ ] **File viewer modal** - render_file_viewer() with download
- [ ] **File download** - Proper blob creation and download

#### State Management
- [ ] **error_message** state field
- [ ] **uploading** state field  
- [ ] **file_viewer** state (filename, content)
- [ ] **updating_app** state

#### Messages Not Handled
- [ ] **AppUpdated** - Show success message
- [ ] **Error** - Display error modal
- [ ] **FileDropped** - Drag & drop on main area
- [ ] **ClearOutput** - Clear terminal for app

#### WebSocket Features
- [ ] **Reconnect backoff** - Exponential backoff not just 1 second
- [ ] **Connection state display** - Show connecting/reconnecting
- [ ] **Error display** - Show WebSocket errors

#### Small Details
- [ ] **URL routing** - Update URL when app selected
- [ ] **Metrics formatting** - Exact formatting from V1
- [ ] **Confirmation dialogs** - Exact wording "D3L3T3 TH1S 4PP F0R3V3R?"
- [ ] **Status icons animation** - Pulsing for running apps
- [ ] **Scroll to bottom** - Auto-scroll terminal output

## 🎯 PRIORITY ORDER

1. **Terminal completeness** - Special keys, FitAddon, buffer
2. **Error handling** - Modal, states, messages
3. **File operations** - Download, viewer, drag-drop
4. **Polish** - Animations, scroll, URL

## 💡 LESSON LEARNED

**ALWAYS CHECK ORIGINAL!** Don't assume, don't guess - COPY EXACT BEHAVIOR!

Every time we checked back, we found something wrong:
- TTY input was completely broken
- StdioOutput ignored TTY state  
- UPDATE button was fake
- RunGroups weren't updating

## 🚀 NEXT STEPS

Let's port EVERYTHING systematically:
1. Read original function
2. Find equivalent in new
3. Copy EXACT logic
4. Test it works

NO MORE ASSUMPTIONS! CHECK EVERYTHING!