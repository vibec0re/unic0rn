# 🦄 Runtime Selection & Auto-Detection Plan

## 🎯 Goals
1. Auto-detect runtime on file upload
2. Let users override runtime selection  
3. Store runtime in app metadata
4. Show runtime in UI with cool icons! 

## 📊 App Metadata Enhancement

### Current App Structure
```rust
pub struct App {
    pub uuid: Uuid,
    pub name: String,
    pub rungroup: String,
    pub data: Vec<u8>,
    pub manifest: Option<AppManifest>,
    // Missing: runtime info!
}
```

### Enhanced App Structure
```rust
pub struct App {
    pub uuid: Uuid,
    pub name: String,
    pub rungroup: String,
    pub data: Vec<u8>,
    pub manifest: Option<AppManifest>,
    pub runtime: RuntimeSelection,  // NEW! 🎉
}

#[derive(Serialize, Deserialize, Clone)]
pub enum RuntimeSelection {
    Native,                    // Direct WASM execution
    Python { version: String }, // Python interpreter
    Ruby { version: String },   // Ruby interpreter  
    Node { version: String },   // Node.js runtime
    Auto,                      // Auto-detect (default)
}
```

## 🔍 Auto-Detection Flow

### On Upload
```rust
// websocket/handlers/file_operations.rs

async fn handle_upload(data: Vec<u8>, filename: String) -> Result<()> {
    // 1. Auto-detect runtime
    let detected_runtime = detect_runtime(&data, &filename);
    
    // 2. Create app with detected runtime
    let app = App {
        uuid: Uuid::new_v4(),
        name: filename.clone(),
        runtime: detected_runtime,
        data,
        // ...
    };
    
    // 3. Send confirmation with runtime info
    send_message(ServerMessage::UploadComplete {
        uuid: app.uuid,
        filename,
        runtime: format_runtime(&app.runtime), // "🐍 Python 3.13"
    });
}

fn detect_runtime(data: &[u8], filename: &str) -> RuntimeSelection {
    // 1. Check if it's WASM (magic bytes)
    if is_wasm_component(data) || is_wasm_module(data) {
        return RuntimeSelection::Native;
    }
    
    // 2. Check file extension
    match Path::new(filename).extension().and_then(|e| e.to_str()) {
        Some("py") | Some("pyw") => {
            RuntimeSelection::Python { 
                version: "3.13".to_string() 
            }
        },
        Some("rb") | Some("ruby") => {
            RuntimeSelection::Ruby { 
                version: "3.3".to_string() 
            }
        },
        Some("js") | Some("mjs") => {
            RuntimeSelection::Node { 
                version: "20.11".to_string() 
            }
        },
        _ => {
            // 3. Check shebang (first line)
            if let Ok(first_line) = std::str::from_utf8(
                data.split(|&b| b == b'\n').next().unwrap_or(&[])
            ) {
                if first_line.contains("python") {
                    return RuntimeSelection::Python { 
                        version: "3.13".to_string() 
                    };
                }
                if first_line.contains("ruby") {
                    return RuntimeSelection::Ruby { 
                        version: "3.3".to_string() 
                    };
                }
                if first_line.contains("node") {
                    return RuntimeSelection::Node { 
                        version: "20.11".to_string() 
                    };
                }
            }
            
            RuntimeSelection::Auto // Couldn't detect
        }
    }
}
```

## 🎮 Runtime Selection UI

### WebSocket Messages
```rust
// New message types in unic0rn_data

#[derive(Serialize, Deserialize)]
pub enum ClientMessage {
    // ...existing...
    
    // NEW: Update app runtime
    UpdateRuntime { 
        uuid: Uuid, 
        runtime: RuntimeSelection 
    },
    
    // NEW: List available runtimes
    ListRuntimes,
}

#[derive(Serialize, Deserialize)]
pub enum ServerMessage {
    // ...existing...
    
    // NEW: Available runtimes
    AvailableRuntimes {
        runtimes: Vec<RuntimeInfo>,
    },
    
    // NEW: Runtime updated
    RuntimeUpdated {
        uuid: Uuid,
        runtime: RuntimeSelection,
    },
}

#[derive(Serialize, Deserialize)]
pub struct RuntimeInfo {
    pub name: String,          // "python"
    pub display_name: String,  // "Python 3.13"
    pub icon: String,          // "🐍"
    pub version: String,       // "3.13"
    pub size_mb: u64,         // 28
}
```

### WebUI Component
```rust
// unic0rn_web_next/src/components/app_card.rs

fn render_runtime_selector(&self) -> Html {
    html! {
        <div class="runtime-selector">
            <span class="runtime-label">{"RUNTIME:"}</span>
            <select 
                onchange={self.on_runtime_change.clone()}
                value={format!("{:?}", self.runtime)}
            >
                <option value="Auto">{"🤖 Auto-detect"}</option>
                <option value="Native">{"⚡ Native WASM"}</option>
                <option value="Python">{"🐍 Python 3.13"}</option>
                <option value="Ruby">{"💎 Ruby 3.3"}</option>
                <option value="Node">{"🟢 Node.js 20"}</option>
            </select>
            
            // Show detected runtime
            {if matches!(self.runtime, RuntimeSelection::Auto) {
                html! {
                    <span class="detected-runtime">
                        {format!("Detected: {}", self.detected_runtime)}
                    </span>
                }
            } else {
                html! {}
            }}
        </div>
    }
}
```

## 🗄️ Repository Storage

### Metadata JSON
```json
// repository/{uuid}/metadata.json
{
  "uuid": "550e8400-e29b-41d4-a716-446655440000",
  "name": "hello.py",
  "rungroup": "~SYS",
  "runtime": {
    "type": "Python",
    "version": "3.13"
  },
  "manifest": {
    "name": "Hello World",
    "version": "1.0.0"
  },
  "created_at": "2024-01-15T10:30:00Z",
  "last_run": "2024-01-15T11:45:00Z"
}
```

## 🚀 Execution with Runtime

### Runner Implementation
```rust
// runner/mod.rs

impl WasmRunner {
    pub async fn run_app(&self, app: &App) -> Result<()> {
        match &app.runtime {
            RuntimeSelection::Native => {
                // Direct WASM execution
                self.run_native_wasm(&app.data).await
            },
            RuntimeSelection::Python { version } => {
                // Use Python runtime
                self.run_with_runtime("python", version, &app.data).await
            },
            RuntimeSelection::Ruby { version } => {
                // Use Ruby runtime
                self.run_with_runtime("ruby", version, &app.data).await
            },
            RuntimeSelection::Auto => {
                // Re-detect at runtime (fallback)
                let detected = detect_runtime(&app.data, &app.name);
                self.run_app_with_runtime(app, detected).await
            },
        }
    }
    
    async fn run_with_runtime(
        &self,
        runtime: &str,
        version: &str,
        script_data: &[u8]
    ) -> Result<()> {
        // Get precompiled runtime module
        let module = self.runtime_modules.get(runtime)
            .ok_or_else(|| format!("{} runtime not available", runtime))?;
        
        // Create sandbox and execute
        // ...
    }
}
```

## 🎨 UI Features

### App List View
```
┌─────────────────────────────────────────────┐
│ APPS:                                       │
├─────────────────────────────────────────────┤
│ 📦 hello.wasm    [⚡ WASM]    [▶️ RUN]       │
│ 🐍 script.py     [🐍 Python]  [▶️ RUN]       │
│ 💎 server.rb     [💎 Ruby]    [▶️ RUN]       │
│ 📄 unknown.txt   [❓ Auto]    [▶️ RUN]       │
└─────────────────────────────────────────────┘
```

### Runtime Badge Component
```rust
fn runtime_badge(runtime: &RuntimeSelection) -> Html {
    let (icon, text, color) = match runtime {
        RuntimeSelection::Native => ("⚡", "WASM", "cyan"),
        RuntimeSelection::Python { .. } => ("🐍", "Python", "green"),
        RuntimeSelection::Ruby { .. } => ("💎", "Ruby", "red"),
        RuntimeSelection::Node { .. } => ("🟢", "Node", "lime"),
        RuntimeSelection::Auto => ("🤖", "Auto", "gray"),
    };
    
    html! {
        <span class={format!("runtime-badge {}", color)}>
            {icon}{" "}{text}
        </span>
    }
}
```

## 📋 Implementation Tasks

### Phase 1: Core Runtime Selection
- [ ] Add RuntimeSelection to App struct
- [ ] Implement detect_runtime function
- [ ] Store runtime in metadata.json
- [ ] Update repository save/load

### Phase 2: WebSocket Integration  
- [ ] Add UpdateRuntime message
- [ ] Add ListRuntimes message
- [ ] Send runtime info on upload
- [ ] Handle runtime updates

### Phase 3: UI Components
- [ ] Add runtime selector to app card
- [ ] Show runtime badges in app list
- [ ] Add runtime icons
- [ ] Show detected vs selected runtime

### Phase 4: Execution
- [ ] Use runtime selection in runner
- [ ] Fallback for Auto selection
- [ ] Error handling for missing runtimes
- [ ] Runtime version compatibility

## 🔥 Quick Implementation

```rust
// Quick win: Just add to App struct and auto-detect

// 1. Update App struct
pub struct App {
    // ...existing fields...
    pub runtime: String, // "native", "python", "ruby", "auto"
}

// 2. Auto-detect on upload
fn detect_runtime_simple(filename: &str) -> String {
    match Path::new(filename).extension().and_then(|e| e.to_str()) {
        Some("wasm") => "native",
        Some("py") => "python",
        Some("rb") => "ruby", 
        Some("js") => "node",
        _ => "auto"
    }.to_string()
}

// 3. Show in UI
html! {
    <span class="runtime">
        {match app.runtime.as_str() {
            "native" => "⚡ WASM",
            "python" => "🐍 Python",
            "ruby" => "💎 Ruby",
            _ => "🤖 Auto"
        }}
    </span>
}
```

## 🦄 Vision

Users can:
1. Upload any file and have runtime auto-detected
2. Override runtime selection if needed
3. See at a glance what runtime each app uses
4. Add new runtimes without code changes

Making Unic0rn the smartest universal code runner! 🚀✨