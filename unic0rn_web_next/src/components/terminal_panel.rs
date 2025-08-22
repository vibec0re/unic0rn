use yew::prelude::*;
use wasm_bindgen::prelude::*;
use crate::types::{AppInfo, ClientMessage};
use crate::contexts::{use_websocket, use_app_context, use_terminal_context};
use base64::Engine;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}

#[derive(Properties, Clone)]
pub struct TerminalPanelProps {
    pub app: Option<AppInfo>,
}

impl PartialEq for TerminalPanelProps {
    fn eq(&self, other: &Self) -> bool {
        // Only re-render if app actually changes
        match (&self.app, &other.app) {
            (None, None) => true,
            (Some(a), Some(b)) => a.metadata.uuid == b.metadata.uuid,
            _ => false,
        }
    }
}

#[function_component(TerminalPanel)]
pub fn terminal_panel(props: &TerminalPanelProps) -> Html {
    let ws_ctx = use_websocket();
    let app_ctx = use_app_context();
    let terminal_ctx = use_terminal_context();
    let terminal_ref = use_node_ref();
    let _input_ref = use_node_ref();
    
    // Debug log component render
    let current_uuid = props.app.as_ref().map(|a| a.metadata.uuid);
    
    if let Some(uuid) = current_uuid {
        gloo::console::log!(format!("🎨 TerminalPanel rendering for app: {}", uuid));
        gloo::console::log!(format!("  TTY attached: {}", terminal_ctx.attached_ttys.contains(&uuid)));
    } else {
        gloo::console::log!("🎨 TerminalPanel rendering with no app selected");
    }
    
    // Clean up other terminals when switching apps
    {
        let current_uuid = current_uuid.clone();
        use_effect_with(
            current_uuid,
            move |uuid| {
                if let Some(uuid) = uuid {
                    gloo::console::log!(format!("🔄 App switched to {}, cleaning other terminals", uuid));
                    
                    // Hide all other terminals, show only current
                    let script = format!(r#"
                        if (window.terminals) {{
                            Object.keys(window.terminals).forEach(key => {{
                                // Hide the terminal divs, not the containers
                                const termDiv = document.getElementById('xterm-' + key);
                                if (termDiv) {{
                                    if (key === '{}') {{
                                        termDiv.style.display = 'block';
                                        console.log('✅ Showing terminal for ' + key);
                                        // Also ensure terminal is properly sized
                                        if (window.terminals[key] && window.terminals[key].element) {{
                                            window.terminals[key].focus();
                                        }}
                                    }} else {{
                                        termDiv.style.display = 'none';
                                        console.log('👻 Hiding terminal for ' + key);
                                    }}
                                }}
                            }});
                        }}
                    "#, uuid);
                    
                    let _ = eval(&script);
                }
                
                || {}
            },
        );
    }
    
    let on_clear = {
        let ws_ctx = ws_ctx.clone();
        let app_ctx = app_ctx.clone();
        if let Some(app) = &props.app {
            let uuid = app.metadata.uuid;
            Callback::from(move |_| {
                // Clear app context outputs
                app_ctx.dispatch(crate::contexts::AppAction::ClearOutput(uuid));
                
                // Clear xterm.js terminal if it exists
                let clear_script = format!(r#"
                    if (window.terminals && window.terminals['{}']) {{
                        window.terminals['{}'].clear();
                        console.log('✨ Terminal cleared for {}');
                    }}
                "#, uuid, uuid, uuid);
                let _ = eval(&clear_script);
                
                // Send clear message to server
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    ClientMessage::ClearOutput { uuid }
                ));
            })
        } else {
            Callback::from(|_| {})
        }
    };
    
    html! {
        <div class="cyber-panel" style="flex: 1; display: flex; flex-direction: column;">
            <div style="padding: 0.5rem; border-bottom: 1px solid var(--grid-lines); background: rgba(0,255,65,0.05); display: flex; justify-content: space-between; align-items: center;">
                <div style="color: var(--matrix-green); font-weight: 600;">
                    {if let Some(app) = &props.app {
                        format!("◢ {} ◣", app.metadata.about.name.to_uppercase())
                    } else {
                        "◢ TERMINAL_OUTPUT ◣".to_string()
                    }}
                </div>
                {if props.app.is_some() {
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
            
            {if let Some(app) = &props.app {
                let uuid = app.metadata.uuid;
                let is_attached = terminal_ctx.attached_ttys.contains(&uuid);
                
                if is_attached {
                    gloo::console::log!(format!("🔥 TTY IS ATTACHED for app {}!", uuid));
                    
                    // Check if terminal already exists before initializing
                    let check_exists_script = format!(r#"
                        !!(window.terminals && window.terminals['{}'])
                    "#, uuid);
                    
                    let terminal_exists = eval(&check_exists_script).as_bool().unwrap_or(false);
                    
                    if !terminal_exists {
                        gloo::console::log!(format!("📝 Terminal doesn't exist yet, will initialize for {}", uuid));
                        
                        // Initialize terminal immediately using a timeout
                        let uuid_for_init = uuid.clone();
                        let terminal_ctx_for_init = terminal_ctx.clone();
                        let _ws_ctx_for_init = ws_ctx.clone();
                        
                        gloo::timers::callback::Timeout::new(100, move || {
                        gloo::console::log!(format!("⏰ Timer triggered for terminal init: {}", uuid_for_init));
                        
                        let container_id = format!("xterm-container-{}", uuid_for_init);
                        let terminal_div_id = format!("xterm-{}", uuid_for_init);
                        let init_script = format!(r#"
                            console.log('🚀 Direct terminal init for {}...');
                            
                            if (!window.terminals) {{
                                window.terminals = {{}};
                            }}
                            
                            // Check if terminal already exists
                            if (window.terminals['{}']) {{
                                console.log('✅ Terminal already exists for {}');
                                // Make sure it's visible
                                const existingDiv = document.getElementById('{}');
                                if (existingDiv) {{
                                    existingDiv.style.display = 'block';
                                }}
                            }} else {{
                            
                            const containerElement = document.getElementById('{}');
                            if (!containerElement) {{
                                console.error('❌ Container {} not found in DOM!');
                            }} else if (typeof Terminal === 'undefined') {{
                                console.error('❌ Terminal (xterm.js) not available!');
                            }} else {{
                            
                            // Create a new div for this terminal
                            const termDiv = document.createElement('div');
                            termDiv.id = '{}';
                            termDiv.style.width = '100%';
                            termDiv.style.height = '100%';
                            containerElement.innerHTML = ''; // Clear container
                            containerElement.appendChild(termDiv);
                            
                            console.log('✅ Creating new terminal for {}');
                            const term = new Terminal({{
                                theme: {{
                                    background: '#0A0A0A',
                                    foreground: '#00FF41',
                                    cursor: '#00FF41'
                                }},
                                fontSize: 14,
                                fontFamily: 'Courier New, monospace',
                                cursorBlink: true,
                                convertEol: true,
                                cols: 120,
                                rows: 30
                            }});
                            
                            term.open(termDiv);
                            
                            // CRITICAL: Focus terminal and make clickable!
                            term.focus();
                            termDiv.onclick = () => {{ 
                                console.log('🎯 Terminal clicked, focusing...');
                                term.focus(); 
                            }};
                            termDiv.style.cursor = 'text';
                            
                            window.terminals['{}'] = term;
                            console.log('✅ Terminal created and opened for {}');
                            }}
                            }}
                        "#, uuid_for_init, uuid_for_init, uuid_for_init, terminal_div_id, container_id, container_id, terminal_div_id, uuid_for_init, uuid_for_init, uuid_for_init);
                        
                        let _ = eval(&init_script);
                        
                        // Write any buffered TTY output
                        if let Some(outputs) = terminal_ctx_for_init.tty_outputs.get(&uuid_for_init) {
                            gloo::console::log!(format!("📦 Writing {} buffered outputs", outputs.len()));
                            for data in outputs {
                                use base64::Engine as _;
                                let encoded = base64::engine::general_purpose::STANDARD.encode(data);
                                let write_script = format!(r#"
                                    if (window.terminals && window.terminals['{}']) {{
                                        const term = window.terminals['{}'];
                                        const binaryString = atob('{}');
                                        // Convert to Uint8Array for proper binary handling
                                        const bytes = new Uint8Array(binaryString.length);
                                        for (let i = 0; i < binaryString.length; i++) {{
                                            bytes[i] = binaryString.charCodeAt(i);
                                        }}
                                        term.write(bytes);
                                        console.log('📦 Wrote buffered output ({} bytes)');
                                    }}
                                "#, uuid_for_init, uuid_for_init, encoded, data.len());
                                let _ = eval(&write_script);
                            }
                        }
                        }).forget();
                    } else {
                        gloo::console::log!(format!("✅ Terminal already exists for {}, skipping init", uuid));
                    }
                    
                    // Old use_effect code - keep for now but it's not working
                    {
                        let uuid = uuid.clone();
                        let ws_ctx = ws_ctx.clone();
                        let terminal_ctx_init = terminal_ctx.clone();
                        // Use uuid as dependency instead of boolean to trigger on app change
                        use_effect_with((uuid, is_attached), move |(uuid, is_attached)| {
                            gloo::console::log!(format!("⚡ use_effect triggered for TTY app {} (attached: {})", uuid, is_attached));
                            
                            let cleanup_uuid = uuid.clone();
                            
                            // Only initialize if actually attached
                            if *is_attached {
                                // Initialize xterm.js terminal after small delay for DOM
                                let uuid_for_init = uuid.clone();
                                let ws_ctx_for_init = ws_ctx.clone();
                                gloo::timers::callback::Timeout::new(50, move || {
                                let terminal_id = format!("xterm-{}", uuid_for_init);
                                let init_script = format!(r#"
                                    console.log('🚀 Starting terminal init for {}...');
                                    
                                    if (!window.terminals) {{
                                        window.terminals = {{}};
                                    }}
                                    
                                    const termElement = document.getElementById('{}');
                                    console.log('🔍 Looking for terminal element:', '{}');
                                    console.log('  Element found:', !!termElement);
                                    console.log('  Terminal available:', !!window.Terminal);
                                    
                                    if (!termElement) {{
                                        console.error('❌ Terminal element not found! Will retry...');
                                        // Retry after a short delay
                                        setTimeout(() => {{
                                            const retryElement = document.getElementById('{}');
                                            if (retryElement && window.Terminal) {{
                                                console.log('✅ Found element on retry!');
                                                // Initialize terminal here
                                            }}
                                        }}, 100);
                                    }}
                                    
                                    if (termElement && window.Terminal) {{
                                        // Clean up any existing terminal
                                        if (window.terminals['{}']) {{
                                            window.terminals['{}'].dispose();
                                        }}
                                        
                                        // Create fresh terminal instance - MAKE SURE IT'S WRITABLE!
                                        const term = new Terminal({{
                                            theme: {{
                                                background: '#0A0A0A',
                                                foreground: '#00FF00',
                                                cursor: '#00FF00',
                                                cursorBlink: true,
                                                selection: 'rgba(0, 255, 0, 0.3)',
                                            }},
                                            fontSize: 14,
                                            fontFamily: 'Courier New, monospace',
                                            cursorBlink: true,
                                            cols: 120,
                                            rows: 30,
                                            convertEol: true,
                                            disableStdin: false,  // CRITICAL: Enable input!
                                            cursorStyle: 'block'
                                        }});
                                        
                                        term.open(termElement);
                                        
                                        // CRITICAL: Focus terminal and make clickable!
                                        term.focus();
                                        termElement.onclick = () => {{ 
                                            console.log('🎯 TTY Terminal clicked, focusing...');
                                            term.focus(); 
                                        }};
                                        termElement.style.cursor = 'text';
                                        
                                        // Fit addon if available
                                        if (window.FitAddon) {{
                                            const fitAddon = new FitAddon.FitAddon();
                                            term.loadAddon(fitAddon);
                                            // Delay fit to ensure terminal is properly sized
                                            setTimeout(() => {{
                                                fitAddon.fit();
                                                console.log(`📐 Terminal fitted: ${{term.cols}}x${{term.rows}}`);
                                            }}, 100);
                                            
                                            // Refit on window resize
                                            window.addEventListener('resize', () => {{
                                                fitAddon.fit();
                                            }});
                                        }}
                                        
                                        window.terminals['{}'] = term;
                                        
                                        // Handle input - send ALL input including arrow keys to server
                                        term.onData((data) => {{
                                            console.log('🎹 TTY onData fired! Data:', data, 'Length:', data.length);
                                            // Store data globally for Rust to read
                                            window.ttyInput = data;
                                            window.ttyInputUuid = '{}';
                                            window.rustTtyHandler = true; // Set flag for Rust
                                            console.log('📡 Dispatching ttyinput event for UUID: {}');
                                            window.dispatchEvent(new CustomEvent('ttyinput'));
                                        }});
                                        
                                        // Also handle special keys that might not trigger onData
                                        term.onKey((event) => {{
                                            const {{ key, domEvent }} = event;
                                            
                                            // Arrow keys generate escape sequences
                                            const specialKeys = {{
                                                'ArrowUp': '\x1b[A',
                                                'ArrowDown': '\x1b[B',
                                                'ArrowRight': '\x1b[C',
                                                'ArrowLeft': '\x1b[D',
                                                'Home': '\x1b[H',
                                                'End': '\x1b[F',
                                                'PageUp': '\x1b[5~',
                                                'PageDown': '\x1b[6~',
                                                'Delete': '\x1b[3~',
                                                'Insert': '\x1b[2~'
                                            }};
                                            
                                            // If it's a special key, send the escape sequence
                                            if (specialKeys[domEvent.key]) {{
                                                window.ttyInput = specialKeys[domEvent.key];
                                                window.ttyInputUuid = '{}';
                                                window.dispatchEvent(new CustomEvent('ttyinput'));
                                                domEvent.preventDefault();
                                            }}
                                        }});
                                        
                                        console.log('✅ Terminal initialized for {}');
                                    }}
                                "#, uuid_for_init, terminal_id, terminal_id, terminal_id, uuid_for_init, uuid_for_init, uuid_for_init, uuid_for_init, uuid_for_init, uuid_for_init, uuid_for_init);
                                
                                let _ = eval(&init_script);
                                gloo::console::log!("Terminal initialized for", uuid_for_init.to_string());
                                
                                // Write any buffered TTY output
                                if let Some(outputs) = terminal_ctx_init.tty_outputs.get(&uuid_for_init) {
                                    for data in outputs {
                                        let encoded = base64::engine::general_purpose::STANDARD.encode(data);
                                        let write_script = format!(r#"
                                                if (window.terminals && window.terminals['{}']) {{
                                                    const term = window.terminals['{}'];
                                                    const binaryString = atob('{}');
                                                    // Convert to Uint8Array for proper binary handling
                                                    const bytes = new Uint8Array(binaryString.length);
                                                    for (let i = 0; i < binaryString.length; i++) {{
                                                        bytes[i] = binaryString.charCodeAt(i);
                                                    }}
                                                    term.write(bytes);
                                                    console.log('📦 Wrote buffered output ({} bytes)');
                                                }}
                                            "#, uuid_for_init, uuid_for_init, encoded, data.len());
                                            let _ = eval(&write_script);
                                        }
                                    }
                                
                                // Set up event listener for TTY input
                                let handler_script = format!(r#"
                                    const handler = function(e) {{
                                        if (window.ttyInputUuid === '{}') {{
                                            window.rustTtyHandler = true;
                                            window.rustTtyHandlerUuid = '{}';
                                        }}
                                    }};
                                    
                                    if (!window.ttyHandlers) {{
                                        window.ttyHandlers = {{}};
                                    }}
                                    
                                    if (window.ttyHandlers['{}']) {{
                                        window.removeEventListener('ttyinput', window.ttyHandlers['{}']);
                                    }}
                                    
                                    window.ttyHandlers['{}'] = handler;
                                    window.addEventListener('ttyinput', handler);
                                "#, uuid_for_init, uuid_for_init, uuid_for_init, uuid_for_init, uuid_for_init);
                                
                                let _ = eval(&handler_script);
                                
                                // Poll for TTY input
                                let uuid_for_poll = uuid_for_init.clone();
                                let ws_for_poll = ws_ctx_for_init.clone();
                                gloo::timers::callback::Interval::new(50, move || {
                                    if let Some(window) = web_sys::window() {
                                        if let Ok(flag) = js_sys::Reflect::get(&window, &"rustTtyHandler".into()) {
                                            if flag.as_bool().unwrap_or(false) {
                                                gloo::console::log!("🚀 Rust detected TTY input flag!");
                                                let _ = js_sys::Reflect::set(&window, &"rustTtyHandler".into(), &false.into());
                                                
                                                if let Ok(input) = js_sys::Reflect::get(&window, &"ttyInput".into()) {
                                                    if let Some(input_str) = input.as_string() {
                                                        gloo::console::log!(format!("📤 Sending TTY input to server: {:?}", input_str));
                                                        let input_bytes = input_str.as_bytes().to_vec();
                                                        ws_for_poll.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                            crate::types::ClientMessage::TTYInput { 
                                                                uuid: uuid_for_poll, 
                                                                data: input_bytes 
                                                            }
                                                        ));
                                                    } else {
                                                        gloo::console::log!("⚠️ TTY input was not a string!");
                                                    }
                                                } else {
                                                    gloo::console::log!("⚠️ Could not get ttyInput from window!");
                                                }
                                            }
                                        }
                                    }
                                    }).forget();
                                }).forget();
                            } else {
                                gloo::console::log!("  Skipping init - not attached");
                            }
                            
                            move || {
                                // Cleanup on unmount
                                let cleanup_script = format!(r#"
                                    if (window.terminals && window.terminals['{}']) {{
                                        window.terminals['{}'].dispose();
                                        delete window.terminals['{}'];
                                    }}
                                "#, cleanup_uuid, cleanup_uuid, cleanup_uuid);
                                
                                let _ = eval(&cleanup_script);
                            }
                        });
                    }
                    
                    // Write TTY output to xterm.js when it arrives
                    {
                        let tty_outputs = terminal_ctx.tty_outputs.get(&uuid).cloned();
                        // Include uuid to ensure we re-initialize when app changes
                        use_effect_with((uuid, tty_outputs.clone()), move |(uuid, outputs)| {
                            if let Some(outputs) = outputs {
                                for data in outputs {
                                    // Write output to xterm.js terminal using base64 to preserve bytes
                                    use base64::Engine as _;
                                    let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
                                    let write_script = format!(r#"
                                        if (window.terminals && window.terminals['{}']) {{
                                            const term = window.terminals['{}'];
                                            // Decode base64 and write raw bytes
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
                            }
                            || {}
                        });
                    }
                    
                    // Each app gets its own terminal container that persists
                    html! {
                        <div class="terminal-container" tabindex="0">
                            <div 
                                ref={terminal_ref}
                                id={format!("xterm-container-{}", uuid)}
                                class="xterm"
                                style="height: 100%; width: 100%; outline: none;"
                                tabindex="0"
                            >
                                // Terminal will be created inside this container
                            </div>
                        </div>
                    }
                } else {
                    gloo::console::log!(format!("📋 Standard output mode for app {} (TTY not attached)", uuid));
                    // Standard output mode - but hide waiting message if app is running
                    let outputs = app_ctx.terminal_outputs.get(&uuid);
                    
                    // Check if app is running - if so, TTY should be attaching soon
                    let is_running = matches!(app.status, crate::types::AppStatus::Running { .. });
                    
                    html! {
                        <div 
                            ref={terminal_ref}
                            id={format!("output-{}", uuid)}
                            style="flex: 1; background: var(--void-black); padding: 0.5rem; overflow: auto; font-family: monospace; font-size: 0.875rem;"
                        >
                            {if let Some(outputs) = outputs {
                                html! {
                                    <pre style="margin: 0; color: var(--matrix-green);">
                                        {outputs.join("")}
                                    </pre>
                                }
                            } else if is_running {
                                // If running, TTY is being attached, show terminal loading
                                html! {
                                    <div style="color: var(--matrix-green); text-align: center; padding: 2rem;">
                                        {"[INITIALIZING TERMINAL...]"}
                                    </div>
                                }
                            } else {
                                // Only show waiting for output for stopped apps
                                html! {
                                    <div style="color: var(--text-muted); text-align: center; padding: 2rem;">
                                        {"[WAITING FOR OUTPUT...]"}
                                    </div>
                                }
                            }}
                        </div>
                    }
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