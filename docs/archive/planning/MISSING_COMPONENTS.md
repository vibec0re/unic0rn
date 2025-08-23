# 🚨 MISSING COMPONENTS IN unic0rn_web_next

## Comparing original unic0rn_web vs unic0rn_web_next

### ✅ ALREADY IMPLEMENTED
- [x] Main layout (3-panel structure)
- [x] Header with UNIC0RN_v4.2.0 and connection status
- [x] Footer with VIBEC0RE::ENGAGED message
- [x] App list in left panel
- [x] Basic app cards with status icons (◆◇⚠)
- [x] Upload modal with drag & drop
- [x] Start/Stop/Delete buttons
- [x] WebSocket connection with CBOR encoding
- [x] Basic contexts (App, WebSocket, Terminal, RunGroup)

### 🚨 CRITICAL MISSING COMPONENTS

#### 1. **RunGroup UI Components** 
- [ ] RunGroup inline buttons in header: `[~SYS] [~STAIRS] [~DISPLAY]`
- [ ] RunGroup dropdown selector in controls panel
- [ ] Active RunGroup glow effect
- [ ] Bottom status bar showing MAX limit when group selected
- [ ] Filter apps by selected RunGroup

#### 2. **File Management System**
- [ ] FILES section in controls panel
- [ ] File list with 📄 icons
- [ ] [+] UPLOAD button for files
- [ ] SHOW/SAVE/D3L buttons per file
- [ ] File viewer modal
- [ ] File upload to specific app
- [ ] File download functionality
- [ ] File deletion with confirmation

#### 3. **App Controls Enhancements**
- [ ] [⚡] UPDATE button for WASM apps (not for Python)
- [ ] Confirmation dialog for DELETE ("D3L3T3 TH1S 4PP F0R3V3R?")
- [ ] APP SUMMARY section showing:
  - STATUS
  - MEMORY usage
  - CPU TIME
  - RUNTIME
  - FILES count and size

#### 4. **TTY/Terminal Features**
- [ ] TTY attachment/detachment
- [ ] XTerm.js actual terminal rendering
- [ ] Terminal input handling
- [ ] TTY buffer management
- [ ] Multiple TTY support

#### 5. **Python App Support**
- [ ] 🐍 emoji display for Python apps
- [ ] Python-specific handling (no UPDATE button)
- [ ] Python script name display

#### 6. **UI Polish & Interactions**
- [ ] Error modal with ⚠ icon
- [ ] Uploading spinner during operations
- [ ] Metrics display (MEM/TIME) on app cards
- [ ] Author info display
- [ ] Proper cyber glow effects on selection
- [ ] RunGroup-based app filtering

#### 7. **State Management Missing**
- [ ] app_files HashMap
- [ ] file_viewer state
- [ ] updating_app state
- [ ] tty_attached HashSet
- [ ] tty_buffer HashMap
- [ ] terminal_outputs HashMap

### 📋 IMPLEMENTATION ORDER

1. **RunGroup Components** (USER SPECIFICALLY REQUESTED!)
2. **File Management System**
3. **Enhanced Controls & APP SUMMARY**
4. **TTY/Terminal Integration**
5. **Python App Support**
6. **UI Polish & Error Handling**

### 🔥 IMMEDIATE PRIORITY
User explicitly mentioned: "tons things missing !! see orig web/ plz keep list of components!!! typ rungroup"

**START WITH RUNGROUP COMPONENTS!**