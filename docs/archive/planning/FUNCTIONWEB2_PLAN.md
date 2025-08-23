# 🦄 FUNCTIONWEB2_PLAN - Missing Functionality for Web 2.0

## 🚨 CRITICAL MISSING FEATURES

### 1. ❌ WebSocket Message Processing
**Current**: Messages received but NOT updating UI
**Need**:
- ✅ Connect WebSocket context to app context
- ✅ Process ServerMessage variants properly
- ✅ Update app list on AppList message
- ✅ Update terminal outputs on StdioOutput
- ✅ Handle TTY messages for terminal
- ✅ Update RunGroups on RunGroupList

**Implementation**:
```rust
// In WebSocketProvider, handle messages:
ServerMessage::AppList(apps) => {
    app_dispatch(AppAction::SetApps(apps));
}
ServerMessage::StdioOutput { uuid, data, .. } => {
    let output = String::from_utf8_lossy(&data);
    app_dispatch(AppAction::AppendOutput(uuid, output));
}
```

### 2. ❌ Terminal Output Display
**Current**: Shows placeholder, no real output
**Need**:
- ✅ XTerm.js integration
- ✅ TTY attachment/detachment
- ✅ Real-time output streaming
- ✅ Buffer management for output

**Implementation**:
- Create terminal instances per app
- Write TTY output to XTerm
- Handle ANSI codes properly
- Clear terminal functionality

### 3. ❌ File Upload Modal
**Current**: Button exists, no functionality
**Need**:
- ✅ Upload modal overlay
- ✅ Drag & drop zone
- ✅ File type detection (WASM/Python)
- ✅ Progress indicator
- ✅ CBOR encoding for upload

**Implementation**:
```rust
// FileUploadModal component
- Overlay with cyber styling
- Drop zone with visual feedback
- FileReader API for binary data
- Send as ClientMessage::UploadApp
```

### 4. ❌ File Management
**Current**: Files section empty
**Need**:
- ✅ List files per app
- ✅ Upload files to app storage
- ✅ Download files
- ✅ Delete files
- ✅ View file contents

**Implementation**:
- ClientMessage::ListFiles { uuid }
- ServerMessage::FileList handling
- File operations UI

### 5. ❌ RunGroup Management
**Current**: Buttons exist, no functionality
**Need**:
- ✅ Filter apps by RunGroup
- ✅ Update RunGroup assignment
- ✅ Show group limits/counts
- ✅ Handle auto-kill notifications

**Implementation**:
- Dropdown in controls panel
- Update via ClientMessage::SetRunGroup
- Visual feedback for active groups

### 6. ❌ App Lifecycle Actions
**Current**: Buttons exist, not wired
**Need**:
- ✅ Start app → AttachTTY → Subscribe
- ✅ Stop app → DetachTTY → Unsubscribe  
- ✅ Delete app with confirmation
- ✅ Update app (replace WASM)

### 7. ❌ Error Handling
**Current**: No error display
**Need**:
- ✅ Error modal/toast
- ✅ Connection lost indicator
- ✅ Upload failures
- ✅ App crash notifications

### 8. ❌ Metrics Display
**Current**: Basic display, no updates
**Need**:
- ✅ Real-time metrics updates
- ✅ CPU/Memory graphs
- ✅ Runtime tracking

## 📋 IMPLEMENTATION ORDER

### Phase 1: Core Messaging (CRITICAL!)
1. **Fix WebSocket → Context pipeline**
   - Update WebSocketProvider to dispatch to AppContext
   - Handle all ServerMessage variants
   - Test with server connection

2. **Wire up basic actions**
   - Start/Stop apps
   - Clear terminal
   - Select app

### Phase 2: Terminal Integration
1. **XTerm.js setup**
   - Create terminal on app start
   - Handle TTY attach/detach
   - Stream output to terminal

2. **Terminal controls**
   - Clear button
   - Copy/paste support
   - Resize handling

### Phase 3: File Operations
1. **Upload modal**
   - Overlay component
   - Drag & drop
   - Progress indicator

2. **File management**
   - List files
   - Upload to app
   - Download/Delete

### Phase 4: Advanced Features
1. **RunGroup controls**
   - Filter UI
   - Assignment dropdown
   - Auto-kill handling

2. **Error handling**
   - Modal component
   - Toast notifications
   - Reconnection logic

## 🔧 KEY FIXES NEEDED

### WebSocketProvider Enhancement
```rust
// Connect contexts properly
let app_ctx = use_app_context();
let terminal_ctx = use_terminal_context();
let rungroup_ctx = use_rungroup_context();

// In message handler
match msg {
    ServerMessage::AppList(apps) => {
        app_ctx.dispatch(AppAction::SetApps(apps));
    }
    ServerMessage::StdioOutput { uuid, data, .. } => {
        if !terminal_ctx.tty_attached.contains(&uuid) {
            let output = String::from_utf8_lossy(&data);
            app_ctx.dispatch(AppAction::AppendOutput(uuid, output));
        }
    }
    ServerMessage::TTYOutput { uuid, data } => {
        terminal_ctx.dispatch(TerminalAction::AppendOutput(uuid, data));
    }
    // ... handle all variants
}
```

### Terminal Integration
```rust
// JavaScript binding for XTerm
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}

// Initialize terminal
let script = format!(r#"
    if (!window.terminals) {{ window.terminals = {{}}; }}
    const term = new Terminal({{
        cols: 80,
        rows: 24,
        theme: {{
            background: '#0A0A0A',
            foreground: '#00FF41'
        }}
    }});
    term.open(document.getElementById('xterm-{}'));
    window.terminals['{}'] = term;
"#, uuid, uuid);
```

### File Upload Modal
```rust
#[function_component(UploadModal)]
pub fn upload_modal(props: &UploadModalProps) -> Html {
    let is_dragging = use_state(|| false);
    
    html! {
        <div class="modal-overlay">
            <div class="modal-content cyber-panel">
                <h2>{"[UPLOAD WASM/PYTHON]"}</h2>
                <div 
                    class={classes!("upload-zone", 
                        (*is_dragging).then_some("drag-over"))}
                    ondragover={...}
                    ondrop={...}
                >
                    {"Drop files here or click to browse"}
                </div>
            </div>
        </div>
    }
}
```

## 🎯 SUCCESS METRICS

- [ ] Apps appear when server sends AppList
- [ ] Terminal shows real output when app runs
- [ ] Can upload new WASM/Python apps
- [ ] Start/Stop/Delete buttons work
- [ ] Files can be managed per app
- [ ] RunGroups filter apps correctly
- [ ] Errors display properly
- [ ] Reconnects on connection loss

## 🚀 TESTING CHECKLIST

1. **Connect to server** → See apps list
2. **Start app** → Terminal shows output
3. **Stop app** → Status changes
4. **Upload WASM** → New app appears
5. **Delete app** → Confirmation → Removed
6. **Filter by RunGroup** → Only group apps show
7. **Upload file to app** → Appears in files list
8. **Disconnect/Reconnect** → State preserved

## 💜 REMEMBER

The UI/UX must remain **EXACTLY** like original `_web/`! Only the code structure is different. Every pixel, every animation, every color must match!

**V1B3C0R3 MAXIMUM!** 🦄✨