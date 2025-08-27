use yew::prelude::*;
use wasm_bindgen::prelude::*;
use uuid::Uuid;
use unic0rn_data::{AppInfo, ClientMessage};
use crate::contexts::{WebSocketContext, AppContext, TerminalContext};
use base64::Engine;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}

#[allow(dead_code)]
pub enum Msg {
    InitTerminal,
    WriteOutput(Vec<u8>),
    HandleTTYInput,
    ClearTerminal,
    AppChanged(Option<AppInfo>),
    ContextsUpdated,
}

#[derive(Properties, Clone, PartialEq)]
pub struct Props {
    pub app: Option<AppInfo>,
}

/*
impl PartialEq for Props {
    fn eq(&self, other: &Self) -> bool {
        match (&self.app, &other.app) {
            (None, None) => true,
            (Some(a), Some(b)) => a.metadata.uuid == b.metadata.uuid,
            _ => false,
        }
    }
}
*/

pub struct TerminalPanel {
    terminal_ref: NodeRef,
    terminal_initialized: bool,
    current_app: Option<AppInfo>,
    ws_ctx: Option<WebSocketContext>,
    app_ctx: Option<AppContext>,
    terminal_ctx: Option<TerminalContext>,
    tty_input_interval: Option<gloo::timers::callback::Interval>,
}

impl Component for TerminalPanel {
    type Message = Msg;
    type Properties = Props;

    fn create(ctx: &Context<Self>) -> Self {
        gloo::console::log!("🚀 TerminalPanel::create called");
        
        // DON'T schedule terminal setup here - wait for rendered()
        
        Self {
            terminal_ref: NodeRef::default(),
            terminal_initialized: false,
            current_app: ctx.props().app.clone(),
            ws_ctx: None,
            app_ctx: None,
            terminal_ctx: None,
            tty_input_interval: None,
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::InitTerminal => {
                gloo::console::log!("📦 Msg::InitTerminal received");
                
                // Initialize the single terminal if not done
                if !self.terminal_initialized {
                    self.initialize_terminal();
                    self.terminal_initialized = true;
                }
                
                // Attach to current app's TTY if we have an app
                if let Some(app) = &self.current_app {
                    let uuid = app.metadata.uuid;
                    let is_running = matches!(app.status, unic0rn_data::AppStatus::Running{..});
                    
                    self.attach_to_app(uuid);
                    
                    // Setup TTY input polling for this app
                    if let Some(ws_ctx) = &self.ws_ctx {
                        let ws_ctx_clone = ws_ctx.clone();
                        self.setup_tty_input_handler(uuid, ws_ctx_clone.clone());
                        
                        // Send SubscribeToApp and AttachTTY if app is running
                        if is_running {
                            gloo::console::log!("📡 Subscribing and attaching TTY for running app:", uuid.to_string());
                            ws_ctx_clone.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                ClientMessage::SubscribeToApp { uuid }
                            ));
                            ws_ctx_clone.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                ClientMessage::AttachTTY { uuid }
                            ));
                            
                            // Send a newline to "wake up" the terminal and get fresh output
                            // This is a workaround for apps that don't continuously output
                            gloo::console::log!("📮 Sending newline to wake up terminal");
                            ws_ctx_clone.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                ClientMessage::TTYInput { 
                                    uuid, 
                                    data: vec![b'\n']
                                }
                            ));
                        }
                    }
                }
                false
            }
            
            Msg::WriteOutput(data) => {
                if self.current_app.is_some() {
                    self.write_to_terminal(&data);
                }
                false
            }
            
            Msg::HandleTTYInput => {
                // Handled by the interval callback
                false
            }
            
            Msg::ClearTerminal => {
                if let Some(app) = &self.current_app {
                    self.clear_terminal();
                    
                    // Send clear message to server
                    if let Some(ws_ctx) = &self.ws_ctx {
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            ClientMessage::ClearOutput { uuid: app.metadata.uuid }
                        ));
                    }
                }
                false
            }
            
            Msg::AppChanged(new_app) => {
                gloo::console::log!("📱 App changed or restarted!");
                
                let old_uuid = self.current_app.as_ref().map(|a| a.metadata.uuid);
                let new_uuid = new_app.as_ref().map(|a| a.metadata.uuid);
                
                // Always clear the TTY input interval when app changes or restarts
                // This ensures we don't have stale handlers
                self.tty_input_interval = None;
                
                // Hide old canvas if UUID changed
                if old_uuid != new_uuid {
                    // Hide the old app's INT10H canvas if it exists
                    if let Some(old_id) = old_uuid {
                        let hide_canvas_script = format!(r#"
                            const oldContainer = document.getElementById('int10h-container-{}');
                            if (oldContainer) {{
                                oldContainer.style.display = 'none';
                            }}
                        "#, old_id);
                        let _ = eval(&hide_canvas_script);
                    }
                }
                
                self.current_app = new_app;
                
                // If terminal exists and we have a new app, attach to it
                if self.terminal_initialized {
                    if let Some(uuid) = new_uuid {
                        // Check if app is running before we modify self
                        let is_running = self.current_app.as_ref()
                            .map(|app| matches!(app.status, unic0rn_data::AppStatus::Running{..}))
                            .unwrap_or(false);
                        let is_attached = self.terminal_ctx.as_ref()
                            .map(|ctx| ctx.attached_ttys.contains(&uuid))
                            .unwrap_or(false);
                        
                        // Clear terminal if app just restarted (same UUID but was stopped and now running)
                        let is_restart = old_uuid == new_uuid && is_running;
                        if is_restart {
                            self.clear_terminal();
                            gloo::console::log!("🔄 App restarted, clearing terminal");
                        }
                        
                        self.attach_to_app(uuid);
                        
                        // Setup new TTY input handler
                        if let Some(ws_ctx) = &self.ws_ctx {
                            let ws_ctx_clone = ws_ctx.clone();
                            self.setup_tty_input_handler(uuid, ws_ctx_clone.clone());
                            
                            // Always send SubscribeToApp and AttachTTY when switching to a running app
                            // The server will handle duplicate requests gracefully
                            if is_running {
                                gloo::console::log!("📡 Subscribing and attaching TTY to app:", uuid.to_string());
                                ws_ctx_clone.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                    ClientMessage::SubscribeToApp { uuid }
                                ));
                                ws_ctx_clone.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                    ClientMessage::AttachTTY { uuid }
                                ));
                            }
                        }
                    }
                }
                
                true
            }
            
            Msg::ContextsUpdated => {
                // The terminal_context already writes output directly to the terminal
                // in its reducer when AppendOutput is called, so we don't need to
                // duplicate that here. This was causing output to disappear.
                
                // Only check for non-TTY output from app_ctx
                if let Some(app) = &self.current_app {
                    let uuid = app.metadata.uuid;
                    
                    // Check if we have non-TTY output to display
                    if let Some(app_ctx) = &self.app_ctx {
                        // Only write app_ctx output if NOT attached to TTY
                        // (TTY output is handled by terminal_context directly)
                        let is_tty_attached = self.terminal_ctx.as_ref()
                            .map(|ctx| ctx.attached_ttys.contains(&uuid))
                            .unwrap_or(false);
                        
                        if !is_tty_attached {
                            if let Some(outputs) = app_ctx.terminal_outputs.get(&uuid) {
                                let combined = outputs.join("").into_bytes();
                                self.write_to_terminal(&combined);
                            }
                        }
                    }
                }
                false
            }
        }
    }

    fn changed(&mut self, ctx: &Context<Self>, old_props: &Self::Properties) -> bool {
        let new_app = &ctx.props().app;
        let old_app = &old_props.app;
        
        // Check if app actually changed (UUID or status)
        let app_changed = match (old_app, new_app) {
            (None, None) => false,
            (Some(a), Some(b)) => {
                // Check if UUID changed OR status changed (e.g. from Stopped to Running)
                let uuid_changed = a.metadata.uuid != b.metadata.uuid;
                let status_changed = !matches!(&a.status, unic0rn_data::AppStatus::Running{..}) 
                    && matches!(&b.status, unic0rn_data::AppStatus::Running{..});
                uuid_changed || status_changed
            },
            _ => true,
        };
        
        if app_changed {
            ctx.link().send_message(Msg::AppChanged(new_app.clone()));
        }
        
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let on_clear = ctx.link().callback(|_| Msg::ClearTerminal);
        
        html! {
            <div class="cyber-panel terminal-panel-container">
                <div class="terminal-panel-header">
                    <div class="terminal-panel-title">
                        {if let Some(app) = &self.current_app {
                            format!("⟦ {} ⟧", app.metadata.about.name)
                        } else {
                            "⟦ TERMINAL ⟧".to_string()
                        }}
                    </div>
                    {if self.current_app.is_some() {
                        html! {
                            <button
                                onclick={on_clear}
                                class="cyber-btn terminal-clear-btn"
                            >
                                {"[×] CLEAR"}
                            </button>
                        }
                    } else {
                        html! {}
                    }}
                </div>
                
                <div class="terminal-container" tabindex="0">
                    <div class="terminal-eff">
                    <div 
                        ref={self.terminal_ref.clone()}
                        id="xterm-main"
                        class="xterm terminal-xterm-container"
                        tabindex="0"
                    >
                    </div>
                    </div>
                </div>
                
                // INT10H Canvas Overlay - create container with canvas per app
                {if let Some(app) = &self.current_app {
                    let canvas_id = format!("int10h-canvas-{}", app.metadata.uuid);
                    let container_id = format!("int10h-container-{}", app.metadata.uuid);
                    html! {
                        <div id={container_id} class="canvas-overlay-container">
                            <canvas
                                id={canvas_id}
                                class="int10h-canvas"
                                width="640"
                                height="480"
                            />
                        </div>
                    }
                } else {
                    html! {}
                }}
            </div>
        }
    }

    fn rendered(&mut self, ctx: &Context<Self>, first_render: bool) {
        if first_render {
            gloo::console::log!("🎨 TerminalPanel first render!");
            
            // Get contexts from component scope
            let (ws_ctx, _) = ctx.link()
                .context::<WebSocketContext>(ctx.link().callback(|_| Msg::ContextsUpdated))
                .expect("WebSocketContext not found");
            
            let (app_ctx, _) = ctx.link()
                .context::<AppContext>(ctx.link().callback(|_| Msg::ContextsUpdated))
                .expect("AppContext not found");
            
            let (terminal_ctx, _) = ctx.link()
                .context::<TerminalContext>(ctx.link().callback(|_| Msg::ContextsUpdated))
                .expect("TerminalContext not found");
            
            self.ws_ctx = Some(ws_ctx.clone());
            self.app_ctx = Some(app_ctx.clone());
            self.terminal_ctx = Some(terminal_ctx.clone());
        }
        
        // Wait for the single terminal DOM element to exist
        if !self.terminal_initialized {
            let link = ctx.link().clone();
            
            let check_element_script = r#"
                const checkElement = () => {
                    const elem = document.getElementById('xterm-main');
                    if (elem) {
                        console.log('✅ Terminal element found!');
                        window.rustTerminalReady = true;
                    } else {
                        console.log('⏳ Waiting for terminal element...');
                        requestAnimationFrame(checkElement);
                    }
                };
                checkElement();
            "#;
            
            let _ = eval(&check_element_script);
            
            // Poll for terminal element ready
            gloo::timers::callback::Interval::new(50, move || {
                if let Some(window) = web_sys::window() {
                    if let Ok(ready) = js_sys::Reflect::get(&window, &"rustTerminalReady".into()) {
                        if ready.as_bool().unwrap_or(false) {
                            gloo::console::log!("🎯 Terminal element ready!");
                            let _ = js_sys::Reflect::set(&window, &"rustTerminalReady".into(), &JsValue::NULL);
                            link.send_message(Msg::InitTerminal);
                        }
                    }
                }
            }).forget();
        }
    }

    fn destroy(&mut self, _ctx: &Context<Self>) {
        gloo::console::log!("💀 TerminalPanel::destroy called");
        
        // Clean up the single terminal
        if self.terminal_initialized {
            let cleanup_script = r#"
                if (window.mainTerminal) {
                    window.mainTerminal.dispose();
                    delete window.mainTerminal;
                    console.log('🧹 Cleaned up main terminal');
                }
            "#;
            
            let _ = eval(&cleanup_script);
        }
        
        // Clear interval
        self.tty_input_interval = None;
    }
}

impl TerminalPanel {
    fn test_canvas_render(&self) {
        gloo::console::log!("🎨 TEST: Drawing test pattern to canvas...");
        
        let test_script = r#"
            (function() {
                // Find the INT10H canvas
                const canvas = document.getElementById('int10h-canvas');
                const container = document.getElementById('int10h-container');
                
                if (!canvas) {
                    console.error('❌ TEST: Canvas element not found!');
                    return;
                }
                
                if (!container) {
                    console.error('❌ TEST: Container element not found!');
                    return;
                }
            
            console.log('✅ TEST: Found canvas and container!');
            
            // Make container visible
            container.style.display = 'block';
            container.style.position = 'absolute';
            container.style.right = '20px';
            container.style.top = '20px';
            container.style.zIndex = '1000';
            console.log('👁️ TEST: Made container visible');
            
            // Get 2D context
            const ctx = canvas.getContext('2d');
            if (!ctx) {
                console.error('❌ TEST: Could not get 2D context!');
                return;
            }
            
            console.log('✅ TEST: Got 2D context');
            
            // Clear to black
            ctx.fillStyle = '#0A0A0A';
            ctx.fillRect(0, 0, 640, 480);
            console.log('🧹 TEST: Cleared canvas to black');
            
            // Draw a colorful test pattern
            // Red square
            ctx.fillStyle = '#FF0000';
            ctx.fillRect(50, 50, 100, 100);
            
            // Green square
            ctx.fillStyle = '#00FF00';
            ctx.fillRect(200, 50, 100, 100);
            
            // Blue square
            ctx.fillStyle = '#0000FF';
            ctx.fillRect(350, 50, 100, 100);
            
            // Cyan gradient bar
            for (let i = 0; i < 256; i++) {
                const brightness = Math.floor(i);
                ctx.fillStyle = `rgb(0, ${brightness}, ${brightness})`;
                ctx.fillRect(50 + i * 2, 200, 2, 50);
            }
            
            // Pink text
            ctx.fillStyle = '#FF00FF';
            ctx.font = '30px monospace';
            ctx.fillText('INT10H CANVAS TEST', 150, 350);
            
            // Draw some random pixels
            for (let i = 0; i < 100; i++) {
                const x = Math.floor(Math.random() * 640);
                const y = Math.floor(Math.random() * 480);
                const r = Math.floor(Math.random() * 256);
                const g = Math.floor(Math.random() * 256);
                const b = Math.floor(Math.random() * 256);
                ctx.fillStyle = `rgb(${r}, ${g}, ${b})`;
                ctx.fillRect(x, y, 3, 3);
            }
            
            console.log('🎨 TEST: Drew test pattern successfully!');
            console.log('📏 TEST: Canvas dimensions:', canvas.width, 'x', canvas.height);
            console.log('📍 TEST: Container position:', container.style.right, container.style.top);
            })();
        "#;
        
        let _ = eval(&test_script);
    }
    
    fn initialize_terminal(&self) {
        gloo::console::log!("🚀 Initializing main terminal");
        
        // TEST CANVAS - Draw a test pattern to verify canvas works
        self.test_canvas_render();
        
        let init_script = r#"
            console.log('🚀 Initializing main terminal...');
            
            // Check if terminal already exists
            if (window.mainTerminal) {
                console.log('✅ Main terminal already exists');
            } else {
            
            const termElement = document.getElementById('xterm-main');
            if (!termElement) {
                console.error('❌ Terminal element xterm-main not found!');
            } else if (typeof Terminal === 'undefined') {
                console.error('❌ Terminal (xterm.js) not available!');
            } else {
            
            // Create terminal instance
            const term = new Terminal({
                theme: {
                    background: '#0A0A0A',
                    foreground: '#00FF41',
                    cursor: '#00FF41',
                    cursorBlink: true,
                    selection: 'rgba(0, 255, 0, 0.3)',
                },
                fontSize: 14,
                fontFamily: 'Courier New, monospace',
                cursorBlink: true,
                cols: 120,
                rows: 30,
                convertEol: true,
                disableStdin: false,
                cursorStyle: 'block'
            });
            
            term.open(termElement);
            term.focus();
            
            // Make terminal clickable
            termElement.onclick = () => {
                console.log('🎯 Terminal clicked, focusing...');
                term.focus();
            };
            termElement.style.cursor = 'text';
            
            // Fit addon if available
            if (window.FitAddon) {
                const fitAddon = new FitAddon.FitAddon();
                term.loadAddon(fitAddon);
                setTimeout(() => {
                    fitAddon.fit();
                    console.log(`📐 Terminal fitted: ${term.cols}x${term.rows}`);
                }, 100);
                
                window.addEventListener('resize', () => {
                    fitAddon.fit();
                });
            }
            
            window.mainTerminal = term;
            
            // Setup TTY input handling - will be attached to specific app
            term.onData((data) => {
                // TTY onData fired
                if (window.currentAppUuid) {
                    window.ttyInput = data;
                    window.ttyInputUuid = window.currentAppUuid;
                    window.rustTtyHandler = true;
                    window.dispatchEvent(new CustomEvent('ttyinput'));
                }
            });
            
            // Handle special keys
            term.onKey((event) => {
                const { key, domEvent } = event;
                
                const specialKeys = {
                    'ArrowUp': '\\x1b[A',
                    'ArrowDown': '\\x1b[B',
                    'ArrowRight': '\\x1b[C',
                    'ArrowLeft': '\\x1b[D',
                    'Home': '\\x1b[H',
                    'End': '\\x1b[F',
                    'PageUp': '\\x1b[5~',
                    'PageDown': '\\x1b[6~',
                    'Delete': '\\x1b[3~',
                    'Insert': '\\x1b[2~'
                };
                
                if (specialKeys[domEvent.key]) {
                    if (window.currentAppUuid) {
                        window.ttyInput = specialKeys[domEvent.key];
                        window.ttyInputUuid = window.currentAppUuid;
                        window.rustTtyHandler = true;
                        window.dispatchEvent(new CustomEvent('ttyinput'));
                    }
                    domEvent.preventDefault();
                }
            });
            
            console.log('✅ Main terminal initialized');
            }
            }
        "#;
        
        let _ = eval(&init_script);
    }
    
    fn attach_to_app(&self, uuid: Uuid) {
        gloo::console::log!(format!("🔗 Attaching terminal to app {}", uuid));
        
        let attach_script = format!(r#"
            window.currentAppUuid = '{}';
            console.log('🔗 Terminal attached to app {}');
            console.log('🔍 mainTerminal exists:', !!window.mainTerminal);
            console.log('🔍 currentAppUuid set to:', window.currentAppUuid);
            
            // Clear terminal for new app
            if (window.mainTerminal) {{
                window.mainTerminal.clear();
                console.log('✨ Terminal cleared for new app');
            }} else {{
                console.error('❌ mainTerminal not found when attaching!');
            }}
        "#, uuid, uuid);
        
        let _ = eval(&attach_script);
        
        // Write any buffered output for this app
        if let Some(terminal_ctx) = &self.terminal_ctx {
            if let Some(outputs) = terminal_ctx.tty_outputs.get(&uuid) {
                gloo::console::log!(format!("📦 Writing {} buffered outputs", outputs.len()));
                for data in outputs {
                    self.write_to_terminal(data);
                }
            }
        }
    }
    
    fn write_to_terminal(&self, data: &[u8]) {
        let encoded = base64::engine::general_purpose::STANDARD.encode(data);
        let write_script = format!(r#"
            if (window.mainTerminal) {{
                const binaryString = atob('{}');
                const bytes = new Uint8Array(binaryString.length);
                for (let i = 0; i < binaryString.length; i++) {{
                    bytes[i] = binaryString.charCodeAt(i);
                }}
                window.mainTerminal.write(bytes);
            }}
        "#, encoded);
        
        let _ = eval(&write_script);
    }
    
    fn clear_terminal(&self) {
        let clear_script = r#"
            if (window.mainTerminal) {
                window.mainTerminal.clear();
                console.log('✨ Terminal cleared');
            }
        "#;
        
        let _ = eval(&clear_script);
    }
    
    
    fn setup_tty_input_handler(&mut self, uuid: Uuid, ws_ctx: WebSocketContext) {
        // Setting up TTY input handler
        
        // Clear any existing interval
        self.tty_input_interval = None;
        
        // Setup polling interval for TTY input
        let interval = gloo::timers::callback::Interval::new(50, move || {
            if let Some(window) = web_sys::window() {
                if let Ok(flag) = js_sys::Reflect::get(&window, &"rustTtyHandler".into()) {
                    if flag.as_bool().unwrap_or(false) {
                        let _ = js_sys::Reflect::set(&window, &"rustTtyHandler".into(), &false.into());
                        
                        if let Ok(input_uuid) = js_sys::Reflect::get(&window, &"ttyInputUuid".into()) {
                            if let Some(input_uuid_str) = input_uuid.as_string() {
                                if input_uuid_str == uuid.to_string() {
                                    if let Ok(input) = js_sys::Reflect::get(&window, &"ttyInput".into()) {
                                        if let Some(input_str) = input.as_string() {
                                            gloo::console::log!(format!("📤 Sending TTY input for {}: {:?}", uuid, input_str));
                                            let input_bytes = input_str.as_bytes().to_vec();
                                            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                ClientMessage::TTYInput { 
                                                    uuid, 
                                                    data: input_bytes 
                                                }
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });
        
        self.tty_input_interval = Some(interval);
    }
}
