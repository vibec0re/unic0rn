use yew::prelude::*;
use wasm_bindgen::prelude::*;
use std::collections::HashSet;
use uuid::Uuid;
use crate::types::{AppInfo, ClientMessage};
use crate::contexts::{WebSocketContext, AppContext, TerminalContext};
use base64::Engine;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}

pub enum Msg {
    InitTerminal,
    WriteOutput(Vec<u8>),
    HandleTTYInput,
    ClearTerminal,
    AppChanged(Option<AppInfo>),
    ContextsUpdated,
}

#[derive(Properties, Clone)]
pub struct Props {
    pub app: Option<AppInfo>,
}

impl PartialEq for Props {
    fn eq(&self, other: &Self) -> bool {
        match (&self.app, &other.app) {
            (None, None) => true,
            (Some(a), Some(b)) => a.metadata.uuid == b.metadata.uuid,
            _ => false,
        }
    }
}

pub struct TerminalPanel {
    terminal_ref: NodeRef,
    initialized_terminals: HashSet<Uuid>,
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
            initialized_terminals: HashSet::new(),
            current_app: ctx.props().app.clone(),
            ws_ctx: None,
            app_ctx: None,
            terminal_ctx: None,
            tty_input_interval: None,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::InitTerminal => {
                gloo::console::log!("📦 Msg::InitTerminal received");
                
                if let Some(app) = &self.current_app {
                    let uuid = app.metadata.uuid;
                    
                    // Only initialize if not already done
                    if !self.initialized_terminals.contains(&uuid) {
                        self.initialize_terminal(uuid);
                        self.initialized_terminals.insert(uuid);
                        
                        // Setup TTY input polling if we have WebSocket context
                        if let Some(ws_ctx) = &self.ws_ctx {
                            self.setup_tty_input_handler(uuid, ws_ctx.clone());
                        }
                    }
                    
                    // Show/hide terminals based on current app
                    self.show_terminal(uuid);
                }
                false
            }
            
            Msg::WriteOutput(data) => {
                if let Some(app) = &self.current_app {
                    self.write_to_terminal(app.metadata.uuid, &data);
                }
                false
            }
            
            Msg::HandleTTYInput => {
                // Handled by the interval callback
                false
            }
            
            Msg::ClearTerminal => {
                if let Some(app) = &self.current_app {
                    self.clear_terminal(app.metadata.uuid);
                    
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
                gloo::console::log!("📱 App changed!");
                
                // Clean up old interval if app changed
                if self.current_app.as_ref().map(|a| a.metadata.uuid) != new_app.as_ref().map(|a| a.metadata.uuid) {
                    self.tty_input_interval = None;
                }
                
                self.current_app = new_app;
                
                // Don't initialize here - let rendered() handle it after DOM is ready
                
                true
            }
            
            Msg::ContextsUpdated => {
                // Check for output updates
                if let Some(app) = &self.current_app {
                    let uuid = app.metadata.uuid;
                    
                    // Write any new output
                    if let Some(terminal_ctx) = &self.terminal_ctx {
                        if terminal_ctx.attached_ttys.contains(&uuid) {
                            if let Some(outputs) = terminal_ctx.tty_outputs.get(&uuid) {
                                for data in outputs {
                                    self.write_to_terminal(uuid, data);
                                }
                            }
                        }
                    } else if let Some(app_ctx) = &self.app_ctx {
                        if let Some(outputs) = app_ctx.terminal_outputs.get(&uuid) {
                            let combined = outputs.join("").into_bytes();
                            self.write_to_terminal(uuid, &combined);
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
        
        // Check if app actually changed
        let app_changed = match (old_app, new_app) {
            (None, None) => false,
            (Some(a), Some(b)) => a.metadata.uuid != b.metadata.uuid,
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
            <div class="cyber-panel" style="flex: 1; display: flex; flex-direction: column;">
                <div style="padding: 0.5rem; border-bottom: 1px solid var(--grid-lines); background: rgba(0,255,65,0.05); display: flex; justify-content: space-between; align-items: center;">
                    <div style="color: var(--matrix-green); font-weight: 600;">
                        {if let Some(app) = &self.current_app {
                            format!("◢ {} ◣", app.metadata.about.name.to_uppercase())
                        } else {
                            "◢ TERMINAL_OUTPUT ◣".to_string()
                        }}
                    </div>
                    {if self.current_app.is_some() {
                        html! {
                            <button
                                onclick={on_clear}
                                class="cyber-btn"
                                style="padding: 0.25rem 0.5rem; font-size: 0.75rem;"
                            >
                                {"[×] CLEAR"}
                            </button>
                        }
                    } else {
                        html! {}
                    }}
                </div>
                
                {if let Some(app) = &self.current_app {
                    let uuid = app.metadata.uuid;
                    html! {
                        <div class="terminal-container" tabindex="0">
                            <div 
                                ref={self.terminal_ref.clone()}
                                id={format!("xterm-{}", uuid)}
                                class="xterm"
                                style="height: 100%; width: 100%; outline: none;"
                                tabindex="0"
                            >
                            </div>
                        </div>
                    }
                } else {
                    html! {
                        <div style="flex: 1; display: flex; align-items: center; justify-content: center; color: var(--text-muted);">
                            {"NO APP SELECTED"}
                        </div>
                    }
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
        
        // Wait for the specific terminal DOM element to exist
        if let Some(app) = &self.current_app {
            let uuid = app.metadata.uuid;
            let link = ctx.link().clone();
            
            // Only initialize if we haven't already
            if !self.initialized_terminals.contains(&uuid) {
                let check_element_script = format!(r#"
                    const checkElement = () => {{
                        const elem = document.getElementById('xterm-{}');
                        if (elem) {{
                            console.log('✅ Terminal element found for {}!');
                            window.rustTerminalReady = '{}';
                        }} else {{
                            console.log('⏳ Waiting for terminal element xterm-{}...');
                            requestAnimationFrame(checkElement);
                        }}
                    }};
                    checkElement();
                "#, uuid, uuid, uuid, uuid);
                
                let _ = eval(&check_element_script);
                
                // Poll for terminal element ready
                let uuid_for_poll = uuid.clone();
                gloo::timers::callback::Interval::new(50, move || {
                    if let Some(window) = web_sys::window() {
                        if let Ok(ready_uuid) = js_sys::Reflect::get(&window, &"rustTerminalReady".into()) {
                            if let Some(ready_str) = ready_uuid.as_string() {
                                if ready_str == uuid_for_poll.to_string() {
                                    gloo::console::log!(format!("🎯 Terminal element ready for {}", uuid_for_poll));
                                    let _ = js_sys::Reflect::set(&window, &"rustTerminalReady".into(), &JsValue::NULL);
                                    link.send_message(Msg::InitTerminal);
                                }
                            }
                        }
                    }
                }).forget();
            }
        }
    }

    fn destroy(&mut self, _ctx: &Context<Self>) {
        gloo::console::log!("💀 TerminalPanel::destroy called");
        
        // Clean up all terminals
        for uuid in &self.initialized_terminals {
            let cleanup_script = format!(r#"
                if (window.terminals && window.terminals['{}']) {{
                    window.terminals['{}'].dispose();
                    delete window.terminals['{}'];
                    console.log('🧹 Cleaned up terminal for {}');
                }}
                
                // Clean up event handlers
                if (window.ttyHandlers && window.ttyHandlers['{}']) {{
                    window.removeEventListener('ttyinput', window.ttyHandlers['{}']);
                    delete window.ttyHandlers['{}'];
                }}
            "#, uuid, uuid, uuid, uuid, uuid, uuid, uuid);
            
            let _ = eval(&cleanup_script);
        }
        
        // Clear interval
        self.tty_input_interval = None;
    }
}

impl TerminalPanel {
    fn initialize_terminal(&self, uuid: Uuid) {
        gloo::console::log!(format!("🚀 Initializing terminal for {}", uuid));
        
        let terminal_id = format!("xterm-{}", uuid);
        let init_script = format!(r#"
            console.log('🚀 RAWDOG terminal init for {}...');
            
            if (!window.terminals) {{
                window.terminals = {{}};
            }}
            
            // Check if terminal already exists
            if (window.terminals['{}']) {{
                console.log('✅ Terminal already exists for {}');
            }} else {{
            
            const termElement = document.getElementById('{}');
            if (!termElement) {{
                console.error('❌ Terminal element {} not found!');
            }} else if (typeof Terminal === 'undefined') {{
                console.error('❌ Terminal (xterm.js) not available!');
            }} else {{
            
            // Create terminal instance
            const term = new Terminal({{
                theme: {{
                    background: '#0A0A0A',
                    foreground: '#00FF41',
                    cursor: '#00FF41',
                    cursorBlink: true,
                    selection: 'rgba(0, 255, 0, 0.3)',
                }},
                fontSize: 14,
                fontFamily: 'Courier New, monospace',
                cursorBlink: true,
                cols: 120,
                rows: 30,
                convertEol: true,
                disableStdin: false,
                cursorStyle: 'block'
            }});
            
            term.open(termElement);
            term.focus();
            
            // Make terminal clickable
            termElement.onclick = () => {{
                console.log('🎯 Terminal clicked, focusing...');
                term.focus();
            }};
            termElement.style.cursor = 'text';
            
            // Fit addon if available
            if (window.FitAddon) {{
                const fitAddon = new FitAddon.FitAddon();
                term.loadAddon(fitAddon);
                setTimeout(() => {{
                    fitAddon.fit();
                    console.log(`📐 Terminal fitted: ${{term.cols}}x${{term.rows}}`);
                }}, 100);
                
                window.addEventListener('resize', () => {{
                    fitAddon.fit();
                }});
            }}
            
            window.terminals['{}'] = term;
            
            // Setup TTY input handling
            term.onData((data) => {{
                console.log('🎹 TTY onData fired! Length:', data.length);
                window.ttyInput = data;
                window.ttyInputUuid = '{}';
                window.rustTtyHandler = true;
                window.dispatchEvent(new CustomEvent('ttyinput'));
            }});
            
            // Handle special keys
            term.onKey((event) => {{
                const {{ key, domEvent }} = event;
                
                const specialKeys = {{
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
                }};
                
                if (specialKeys[domEvent.key]) {{
                    window.ttyInput = specialKeys[domEvent.key];
                    window.ttyInputUuid = '{}';
                    window.rustTtyHandler = true;
                    window.dispatchEvent(new CustomEvent('ttyinput'));
                    domEvent.preventDefault();
                }}
            }});
            
            console.log('✅ Terminal initialized for {}');
            }}
            }}
        "#, uuid, uuid, uuid, terminal_id, terminal_id, uuid, uuid, uuid, uuid);
        
        let _ = eval(&init_script);
        
        // Write any buffered output
        if let Some(terminal_ctx) = &self.terminal_ctx {
            if let Some(outputs) = terminal_ctx.tty_outputs.get(&uuid) {
                gloo::console::log!(format!("📦 Writing {} buffered outputs", outputs.len()));
                for data in outputs {
                    self.write_to_terminal(uuid, data);
                }
            }
        }
    }
    
    fn write_to_terminal(&self, uuid: Uuid, data: &[u8]) {
        let encoded = base64::engine::general_purpose::STANDARD.encode(data);
        let write_script = format!(r#"
            if (window.terminals && window.terminals['{}']) {{
                const term = window.terminals['{}'];
                const binaryString = atob('{}');
                const bytes = new Uint8Array(binaryString.length);
                for (let i = 0; i < binaryString.length; i++) {{
                    bytes[i] = binaryString.charCodeAt(i);
                }}
                term.write(bytes);
            }}
        "#, uuid, uuid, encoded);
        
        let _ = eval(&write_script);
    }
    
    fn clear_terminal(&self, uuid: Uuid) {
        let clear_script = format!(r#"
            if (window.terminals && window.terminals['{}']) {{
                window.terminals['{}'].clear();
                console.log('✨ Terminal cleared for {}');
            }}
        "#, uuid, uuid, uuid);
        
        let _ = eval(&clear_script);
    }
    
    fn show_terminal(&self, current_uuid: Uuid) {
        let script = format!(r#"
            if (window.terminals) {{
                Object.keys(window.terminals).forEach(key => {{
                    const termDiv = document.getElementById('xterm-' + key);
                    if (termDiv) {{
                        if (key === '{}') {{
                            termDiv.style.display = 'block';
                            console.log('✅ Showing terminal for ' + key);
                            if (window.terminals[key]) {{
                                window.terminals[key].focus();
                            }}
                        }} else {{
                            termDiv.style.display = 'none';
                            console.log('👻 Hiding terminal for ' + key);
                        }}
                    }}
                }});
            }}
        "#, current_uuid);
        
        let _ = eval(&script);
    }
    
    fn setup_tty_input_handler(&mut self, uuid: Uuid, ws_ctx: WebSocketContext) {
        gloo::console::log!(format!("⚡ Setting up TTY input handler for {}", uuid));
        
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
                                            gloo::console::log!(format!("📤 Sending TTY input: {:?}", input_str));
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