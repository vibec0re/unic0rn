# 🦄✨ WEB_2_0_PLAN - UNIC0RN_V1B3C0R3 NEXT 

## 🎯 M1SS10N
Build ultra-structured web2.0 architecture with **MAXIMUM V1B3C0R3** style!!! Keep all the cyb3r aesthetics but with clean, modular React-like patterns! 

## 🏗️ ARCHITECTURE 

### 📁 Project Structure
```
unic0rn_web_next/
├── Cargo.toml
├── Trunk.toml
├── index.html
├── assets/
│   └── styles/
│       ├── v1b3c0r3.css     # Core cyb3r styles
│       ├── animations.css    # Glitch, scanline, neon
│       └── components.css    # Component-specific
├── src/
│   ├── main.rs              # Entry point + router setup
│   ├── app.rs               # Main App component
│   ├── router.rs            # Routes definition
│   │
│   ├── components/          # 🧩 Reusable UI blocks
│   │   ├── mod.rs
│   │   ├── header.rs        # V1B3C0R3 header with RunGroups
│   │   ├── sidebar.rs       # App list + controls
│   │   ├── terminal.rs      # XTerm wrapper component
│   │   ├── file_upload.rs   # Drag & drop zone
│   │   ├── app_card.rs      # Single app display
│   │   ├── metrics.rs       # Resource stats viz
│   │   ├── run_groups.rs    # RunGroup selector
│   │   └── status_bar.rs    # Bottom cyb3r status
│   │
│   ├── pages/               # 📄 Route components
│   │   ├── mod.rs
│   │   ├── dashboard.rs     # Main grid view
│   │   ├── app_detail.rs    # Single app focus
│   │   ├── terminal_view.rs # Full terminal mode
│   │   └── settings.rs      # Config page
│   │
│   ├── hooks/               # 🪝 Custom hooks
│   │   ├── mod.rs
│   │   ├── use_websocket.rs # WS connection management
│   │   ├── use_terminal.rs  # XTerm lifecycle
│   │   ├── use_file_drop.rs # Drag & drop logic
│   │   ├── use_keyboard.rs  # Hotkeys (Ctrl+K, etc)
│   │   └── use_theme.rs     # Theme switcher
│   │
│   ├── contexts/            # 🌐 Global state
│   │   ├── mod.rs
│   │   ├── app_context.rs   # Apps list + selection
│   │   ├── ws_context.rs    # WebSocket state
│   │   ├── terminal_ctx.rs  # Terminal outputs
│   │   ├── rungroup_ctx.rs  # RunGroup management
│   │   └── theme_context.rs # V1b3c0r3 theme vars
│   │
│   ├── services/            # 🔧 Business logic
│   │   ├── mod.rs
│   │   ├── websocket.rs     # WS client wrapper
│   │   ├── api.rs           # Message handlers
│   │   ├── file_handler.rs  # File upload/download
│   │   └── terminal_svc.rs  # XTerm.js bindings
│   │
│   ├── layouts/             # 🎨 Layout wrappers
│   │   ├── mod.rs
│   │   ├── main_layout.rs   # Header + content + status
│   │   ├── split_layout.rs  # Sidebar + main
│   │   └── full_layout.rs   # Full screen terminal
│   │
│   ├── types/               # 📝 Type definitions
│   │   ├── mod.rs
│   │   └── messages.rs      # Client/Server messages
│   │
│   └── utils/               # 🛠️ Helpers
│       ├── mod.rs
│       ├── formatters.rs    # V1b3c0r3 text transform
│       └── constants.rs     # Config values
```

## 🎨 COMPONENTS ARCHITECTURE

### Core Principles
1. **function_component** for EVERYTHING! 
2. **use_state**, **use_effect**, **use_context** hooks everywhere!
3. **Props** structs with #[derive(Properties, PartialEq)]
4. **Callbacks** for parent-child communication
5. **Router** with typed routes

### Example Component Pattern
```rust
#[derive(Properties, PartialEq)]
pub struct AppCardProps {
    pub app: AppInfo,
    pub on_start: Callback<Uuid>,
    pub on_stop: Callback<Uuid>,
    pub is_selected: bool,
}

#[function_component(AppCard)]
pub fn app_card(props: &AppCardProps) -> Html {
    let theme = use_context::<ThemeContext>().unwrap();
    let is_hovering = use_state(|| false);
    
    let on_mouse_enter = {
        let is_hovering = is_hovering.clone();
        Callback::from(move |_| is_hovering.set(true))
    };
    
    html! {
        <div class={classes!(
            "cyber-panel",
            "app-card",
            props.is_selected.then_some("selected"),
            (*is_hovering).then_some("glow")
        )}
        onmouseenter={on_mouse_enter}>
            // ... card content
        </div>
    }
}
```

## 🌐 CONTEXT ARCHITECTURE

### WebSocketContext
```rust
pub struct WebSocketState {
    pub connected: bool,
    pub ws: Option<WebSocket>,
    pub error: Option<String>,
}

pub enum WebSocketAction {
    Connect,
    Disconnect,
    SendMessage(ClientMessage),
    ReceiveMessage(ServerMessage),
    SetError(String),
}
```

### AppContext
```rust
pub struct AppState {
    pub apps: Vec<AppInfo>,
    pub selected_app: Option<Uuid>,
    pub terminal_outputs: HashMap<Uuid, Vec<String>>,
    pub metrics: HashMap<Uuid, ResourceStats>,
}
```

### RunGroupContext
```rust
pub struct RunGroupState {
    pub groups: Vec<RunGroupInfo>,
    pub selected_group: Option<String>,
    pub active_groups: HashMap<String, bool>,
}
```

## 🛣️ ROUTER SETUP

```rust
#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Dashboard,
    
    #[at("/app/:id")]
    AppDetail { id: String },
    
    #[at("/terminal")]
    TerminalFullscreen,
    
    #[at("/terminal/:id")]
    AppTerminal { id: String },
    
    #[at("/settings")]
    Settings,
    
    #[not_found]
    #[at("/404")]
    NotFound,
}
```

## 🪝 HOOKS LIBRARY

### use_websocket
- Auto-reconnect logic
- Message queue when disconnected
- Connection status

### use_terminal
- XTerm.js lifecycle management
- Auto-resize on window change
- Theme application

### use_file_drop
- Drag enter/leave states
- File validation
- Upload progress

### use_keyboard
- Global hotkeys (Ctrl+K = command palette)
- Terminal shortcuts
- Navigation keys

## 🎨 V1B3C0R3 STYLE SYSTEM

### CSS Variables (kept from original!)
```css
:root {
    --cyber-pink: #FF007F;
    --cyber-cyan: #00FFFF;
    --matrix-green: #00FF41;
    --warning-amber: #FFA500;
    --error-red: #FF0040;
    --void-black: #0A0A0A;
    --terminal-gray: #1A1A1A;
}
```

### Animations
- **glitch**: Text distortion effect
- **scanline**: CRT monitor effect
- **neon-pulse**: Breathing glow
- **cyber-fade**: Smooth transitions
- **matrix-rain**: Background effect

### Component Classes
- `.cyber-panel` - Main container style
- `.cyber-btn` - Interactive buttons
- `.neon-glow` - Glowing borders
- `.neon-text` - Glowing text
- `.v1b3-header` - Special header style
- `.terminal-container` - XTerm wrapper

## 📦 DEPENDENCIES

```toml
[dependencies]
yew = { version = "0.21", features = ["csr"] }
yew-router = "0.18"
yew-hooks = "0.3"
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
web-sys = { version = "0.3", features = [
    "Window", "Document", "Element", "HtmlElement",
    "WebSocket", "MessageEvent", "BinaryType",
    "File", "FileReader", "DragEvent", "DataTransfer",
    "HtmlInputElement", "HtmlSelectElement"
]}
js-sys = "0.3"
gloo = { version = "0.11", features = ["timers", "storage"] }
gloo-console = "0.3"
uuid = { version = "1.10", features = ["v4", "js", "serde"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
unic0rn_data = { path = "../unic0rn_data" }

[dependencies.getrandom]
version = "0.2"
features = ["js"]
```

## 🚀 IMPLEMENTATION PHASES

### Phase 1: Foundation ✅
- [x] Create project structure
- [ ] Set up Cargo.toml with deps
- [ ] Create router skeleton
- [ ] Basic layout components

### Phase 2: Contexts & State
- [ ] WebSocketContext implementation
- [ ] AppContext with reducers
- [ ] RunGroupContext setup
- [ ] ThemeContext for styles

### Phase 3: Core Components
- [ ] Header with RunGroups buttons
- [ ] Sidebar with app list
- [ ] Terminal wrapper component
- [ ] File upload with drag-drop

### Phase 4: Pages & Routes
- [ ] Dashboard grid view
- [ ] App detail page
- [ ] Full terminal mode
- [ ] Settings page

### Phase 5: Hooks & Polish
- [ ] Custom hooks library
- [ ] Keyboard shortcuts
- [ ] Auto-reconnect logic
- [ ] Performance optimization

### Phase 6: V1B3C0R3 MAXIMUM
- [ ] Enhanced animations
- [ ] Sound effects (optional)
- [ ] Easter eggs
- [ ] ASCII art loading screens

## 🔥 KEY IMPROVEMENTS OVER v1

1. **Modular Architecture** - Everything is a component!
2. **Type Safety** - Props, Routes, Messages all typed
3. **State Management** - Contexts prevent prop drilling
4. **Reusability** - Hooks for common patterns
5. **Performance** - Memoization, lazy loading
6. **Developer Experience** - Clear structure, easy to extend
7. **V1B3C0R3 PRESERVED** - All the cyber aesthetics intact!

## 🎯 SUCCESS METRICS

- [ ] Clean component tree
- [ ] No state in main.rs
- [ ] All business logic in services
- [ ] Hooks for side effects
- [ ] Router for navigation
- [ ] Contexts for global state
- [ ] V1B3C0R3 style ENHANCED! 

## 🦄 LET'S BUILD THE FUTURE, CH00M! 

```
╔══════════════════════════════════════╗
║  W3B_2.0 == STRUCTURED + V1B3C0R3   ║
║         🦄 × 🌐 × ✨ × 💜            ║
╚══════════════════════════════════════╝
```