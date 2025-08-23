use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{BinaryType, DragEvent, File, FileReader, HtmlInputElement, MessageEvent, WebSocket};
use yew::prelude::*;
use yew_router::prelude::*;
use js_sys::Function;

use unic0rn_data::*;
use uuid::Uuid;

// XTerm.js bindings
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}

pub enum Msg {
    Connect,
    Disconnected,
    MessageReceived(ServerMessage),
    SendMessage(ClientMessage),
    RefreshApps,
    SelectApp(Uuid),
    StartApp(Uuid),
    StopApp(Uuid),
    DeleteApp(Uuid),
    UpdateApp(Uuid),
    ClearTerminal(Uuid),
    FileDropped(File),
    FileLoaded(Vec<u8>, String),
    ToggleUpload,
    ToggleUpdate(Uuid),
    // File management
    RefreshFiles(Uuid),
    UploadFileToApp(Uuid, File),
    FileUploadedToApp(Uuid, String, Vec<u8>),
    DownloadFile(Uuid, String),
    ShowFile(Uuid, String),
    DeleteStorageFile(Uuid, String),
    CloseFileViewer,
    ClearError,
    // TTY operations
    AttachTTY(Uuid),
    DetachTTY(Uuid),
    InitTerminal(Uuid),
    TTYInput(Uuid, Vec<u8>),
    TTYOutputReceived(Uuid, Vec<u8>),
    // RunGroups
    ListRunGroups,
    SetRunGroup(Uuid, String),
    SelectRunGroup(String),
    RunGroupsReceived(Vec<unic0rn_data::RunGroupInfo>),
    AppKilledNotification(Uuid, Uuid, String),
}

pub struct App {
    ws: Option<WebSocket>,
    connected: bool,
    apps: Vec<AppInfo>,
    terminal_outputs: std::collections::HashMap<Uuid, Vec<String>>,
    show_upload: bool,
    uploading: bool,  // Show spinner during upload
    error_message: Option<String>,  // Error dialog message
    updating_app: Option<Uuid>,
    app_files: std::collections::HashMap<Uuid, Vec<unic0rn_data::FileInfo>>,
    viewing_file: Option<(Uuid, String, String)>, // (app_uuid, filename, content)
    selected_app: Option<Uuid>,
    app_metrics: std::collections::HashMap<Uuid, unic0rn_data::ResourceStats>,
    // TTY state
    tty_attached: std::collections::HashSet<Uuid>,  // Multiple apps can have TTY attached
    terminal_ref: NodeRef,
    tty_buffer: std::collections::HashMap<Uuid, Vec<Vec<u8>>>, // Buffer TTY output until terminal ready
    // RunGroups
    run_groups: Vec<unic0rn_data::RunGroupInfo>,
    selected_group: Option<String>,
}

impl Component for App {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::Connect);

        // Check URL for app UUID
        let selected_app = if let Some(window) = web_sys::window() {
            if let Ok(location) = window.location().pathname() {
                if location.starts_with("/app/") {
                    location
                        .strip_prefix("/app/")
                        .and_then(|s| Uuid::parse_str(s).ok())
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        Self {
            ws: None,
            connected: false,
            apps: vec![],
            terminal_outputs: std::collections::HashMap::new(),
            show_upload: false,
            uploading: false,
            error_message: None,
            updating_app: None,
            app_files: std::collections::HashMap::new(),
            viewing_file: None,
            selected_app,
            app_metrics: std::collections::HashMap::new(),
            tty_attached: std::collections::HashSet::new(),
            terminal_ref: NodeRef::default(),
            tty_buffer: std::collections::HashMap::new(),
            run_groups: vec![],
            selected_group: None,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Connect => {
                let ws = WebSocket::new("ws://localhost:3030/ws").unwrap();
                ws.set_binary_type(BinaryType::Arraybuffer);

                let link = ctx.link().clone();
                let onmessage = Closure::wrap(Box::new(move |e: MessageEvent| {
                    if let Ok(array_buffer) = e.data().dyn_into::<js_sys::ArrayBuffer>() {
                        let array = js_sys::Uint8Array::new(&array_buffer);
                        let bytes = array.to_vec();

                        if let Ok(msg) = serde_cbor::from_slice::<ServerMessage>(&bytes) {
                            link.send_message(Msg::MessageReceived(msg));
                        }
                    }
                }) as Box<dyn FnMut(MessageEvent)>);

                ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
                onmessage.forget();

                let link = ctx.link().clone();
                let onopen = Closure::wrap(Box::new(move |_| {
                    link.send_message(Msg::RefreshApps);
                }) as Box<dyn FnMut(JsValue)>);
                ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
                onopen.forget();

                let link = ctx.link().clone();
                let onerror = Closure::wrap(Box::new(move |_| {
                    link.send_message(Msg::Disconnected);
                }) as Box<dyn FnMut(JsValue)>);
                ws.set_onerror(Some(onerror.as_ref().unchecked_ref()));
                onerror.forget();

                self.ws = Some(ws);
                self.connected = true;
                true
            }

            Msg::Disconnected => {
                self.connected = false;
                self.ws = None;
                true
            }

            Msg::MessageReceived(msg) => {
                web_sys::console::log_1(&format!("🔍 WebUI received message: {:?}", msg).into());
                match msg {
                    ServerMessage::AppList(apps) => {
                        self.apps = apps.clone();
                        // Auto-refresh files for all apps
                        for app in &apps {
                            ctx.link()
                                .send_message(Msg::SendMessage(ClientMessage::ListFiles {
                                    uuid: app.metadata.uuid,
                                }));
                        }
                    }
                    ServerMessage::AppStarted { uuid, .. } => {
                        ctx.link().send_message(Msg::RefreshApps);
                        ctx.link()
                            .send_message(Msg::SendMessage(ClientMessage::SubscribeToApp { uuid }));
                        // Refresh files for the started app
                        ctx.link()
                            .send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                    }
                    ServerMessage::AppStopped { uuid, .. } => {
                        // Don't clear terminal - keep output visible after stop
                        ctx.link().send_message(Msg::RefreshApps);
                        // Refresh files after app stops (may have created new files!)
                        ctx.link()
                            .send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                    }
                    ServerMessage::StdioOutput {
                        uuid,
                        output_type: _,
                        data,
                    } => {
                        // IGNORE StdioOutput when TTY is attached - TTY handles all output
                        if !self.tty_attached.contains(&uuid) {
                            // Only handle StdioOutput for non-TTY apps
                            // Write output directly to xterm.js terminal  
                            // Use base64 to preserve all bytes including newlines
                            let encoded = base64::encode(&data);
                            let write_script = format!(r#"
                                if (window.terminals && window.terminals['{}']) {{
                                    const term = window.terminals['{}'];
                                    // Decode base64 to UTF-8 string properly
                                    const binaryString = atob('{}');
                                    // Convert binary string to Uint8Array
                                    const bytes = new Uint8Array(binaryString.length);
                                    for (let i = 0; i < binaryString.length; i++) {{
                                        bytes[i] = binaryString.charCodeAt(i);
                                    }}
                                    // Decode UTF-8 bytes to string
                                    const decoder = new TextDecoder('utf-8');
                                    const text = decoder.decode(bytes);
                                    term.write(text);
                                }}
                            "#, uuid, uuid, encoded);
                            
                            let _ = eval(&write_script);
                        }
                    }
                    ServerMessage::AppAdded { uuid } => {
                        ctx.link().send_message(Msg::RefreshApps);
                        self.show_upload = false;
                        self.uploading = false;  // Clear uploading state
                        // Refresh files for the new app
                        ctx.link()
                            .send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                        // NO AUTOSTART - manual only!
                    }
                    ServerMessage::Error { code: _, message } => {
                        // Show error dialog
                        self.error_message = Some(message.clone());
                        self.uploading = false;
                        // Show error in console and close upload dialog
                        web_sys::console::error_1(&format!("Upload error: {}", message).into());
                        self.show_upload = false;
                    }
                    ServerMessage::FileList { uuid, files } => {
                        self.app_files.insert(uuid, files);
                    }
                    ServerMessage::FileUploaded { uuid, filename: _ } => {
                        // Refresh file list
                        ctx.link()
                            .send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                    }
                    ServerMessage::FileData {
                        uuid,
                        filename,
                        data,
                    } => {
                        // Check if this is for viewing or downloading
                        if let Some((view_uuid, view_filename, _)) = &self.viewing_file {
                            if view_uuid == &uuid && view_filename == &filename {
                                // Show file content
                                let content = String::from_utf8_lossy(&data).to_string();
                                self.viewing_file = Some((uuid, filename, content));
                                return true;
                            }
                        }

                        // Otherwise trigger download
                        let blob = web_sys::Blob::new_with_u8_array_sequence(&js_sys::Array::of1(
                            &js_sys::Uint8Array::from(&data[..]),
                        ))
                        .unwrap();
                        let url = web_sys::Url::create_object_url_with_blob(&blob).unwrap();

                        let document = web_sys::window().unwrap().document().unwrap();
                        let a = document.create_element("a").unwrap();
                        a.set_attribute("href", &url).unwrap();
                        a.set_attribute("download", &filename).unwrap();
                        a.dyn_ref::<web_sys::HtmlElement>().unwrap().click();

                        web_sys::Url::revoke_object_url(&url).unwrap();
                    }
                    ServerMessage::FileDeleted { uuid, filename: _ } => {
                        // Refresh file list
                        ctx.link()
                            .send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                    }
                    ServerMessage::ResourceMetrics { uuid, metrics } => {
                        self.app_metrics.insert(uuid, metrics);
                    }
                    // TTY messages
                    ServerMessage::TTYAttached { uuid } => {
                        web_sys::console::log_1(&format!("🔌 TTY attached to {}", uuid).into());
                        self.tty_attached.insert(uuid);
                        
                        // If this is the selected app, initialize the terminal
                        if self.selected_app == Some(uuid) {
                            web_sys::console::log_1(&format!("🖥️ Initializing terminal for auto-attached TTY {}", uuid).into());
                            // Trigger terminal initialization immediately
                            ctx.link().send_message(Msg::InitTerminal(uuid));
                        }
                    }
                    ServerMessage::TTYDetached { uuid } => {
                        web_sys::console::log_1(&format!("🔌 TTY detached from {}", uuid).into());
                        self.tty_attached.remove(&uuid);
                    }
                    ServerMessage::TTYOutput { uuid, data } => {
                        // Only process TTY output if this app has TTY attached
                        if self.tty_attached.contains(&uuid) {
                            web_sys::console::log_1(&format!("📥 TTY output for {} ({} bytes)", uuid, data.len()).into());
                            ctx.link().send_message(Msg::TTYOutputReceived(uuid, data));
                        } else {
                            web_sys::console::log_1(&format!("⚠️ Ignoring TTY output for {} (not in attached set)", uuid).into());
                        }
                    }
                    ServerMessage::TTYError { uuid, message } => {
                        web_sys::console::error_1(&format!("TTY Error for {}: {}", uuid, message).into());
                    }
                    ServerMessage::RunGroupList { groups } => {
                        self.run_groups = groups;
                    }
                    ServerMessage::AppKilledForGroup { killed_uuid, started_uuid, group } => {
                        // Show notification about app being killed
                        web_sys::console::log_1(&format!("💀 App {} killed to start {} in group {}", killed_uuid, started_uuid, group).into());
                        // Update messages will be handled via AppList
                        ctx.link().send_message(Msg::AppKilledNotification(killed_uuid, started_uuid, group));
                    }
                    _ => {}
                }
                true
            }

            Msg::SendMessage(msg) => {
                if let Some(ref ws) = self.ws {
                    if let Ok(bytes) = serde_cbor::to_vec(&msg) {
                        let array = js_sys::Uint8Array::from(&bytes[..]);
                        let _ = ws.send_with_array_buffer(&array.buffer());
                    }
                }
                false
            }

            Msg::RefreshApps => {
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::ListApps));
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::ListRunGroups));
                false
            }

            Msg::SelectApp(uuid) => {
                // Dispose all existing terminals and handlers when switching apps
                let cleanup_all_script = r#"
                    if (window.terminals) {
                        console.log('🧹 Disposing all terminals before switching apps');
                        for (const [id, term] of Object.entries(window.terminals)) {
                            console.log(`  Disposing terminal for ${id}`);
                            term.dispose();
                        }
                        window.terminals = {};
                    }
                    
                    // Remove all event handlers
                    if (window.ttyHandlers) {
                        for (const [id, handler] of Object.entries(window.ttyHandlers)) {
                            window.removeEventListener('ttyinput', handler);
                            console.log(`  Removed handler for ${id}`);
                        }
                        window.ttyHandlers = {};
                    }
                "#;
                let _ = eval(cleanup_all_script);
                
                // Clear TTY attachments and buffers
                self.tty_attached.clear();
                self.tty_buffer.clear();
                
                self.selected_app = Some(uuid);
                
                // Clear manual RunGroup selection to let app's RunGroup take effect
                self.selected_group = None;
                
                // Update URL
                if let Some(window) = web_sys::window() {
                    if let Ok(history) = window.history() {
                        let _ = history.push_state_with_url(
                            &wasm_bindgen::JsValue::NULL,
                            "",
                            Some(&format!("/app/{}", uuid)),
                        );
                    }
                }
                
                // Initialize terminal for selected app immediately
                ctx.link().send_message(Msg::AttachTTY(uuid));
                
                true
            }

            Msg::StartApp(uuid) => {
                // Dispose any existing terminal for this app before starting
                let cleanup_script = format!(r#"
                    if (window.terminals && window.terminals['{}']) {{
                        console.log('🧹 Disposing terminal for {} before restart');
                        window.terminals['{}'].dispose();
                        delete window.terminals['{}'];
                    }}
                "#, uuid, uuid, uuid, uuid);
                let _ = eval(&cleanup_script);
                
                // Clear terminal output and buffers before starting
                self.terminal_outputs.remove(&uuid);
                self.tty_buffer.remove(&uuid);
                self.tty_attached.remove(&uuid);
                
                self.selected_app = Some(uuid);
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::StartApp { uuid }));
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::SubscribeToApp { uuid }));
                
                // Initialize terminal immediately after starting
                ctx.link().send_message(Msg::AttachTTY(uuid));
                
                true
            }

            Msg::ClearTerminal(uuid) => {
                // Clear local terminal
                self.terminal_outputs.remove(&uuid);
                // Clear server-side output history
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::ClearOutput { uuid }));
                true
            }

            Msg::ClearError => {
                self.error_message = None;
                true
            }

            // TTY operations
            Msg::AttachTTY(uuid) => {
                // Prevent duplicate TTY attachments
                if self.tty_attached.contains(&uuid) {
                    web_sys::console::log_1(&format!("⚠️ TTY already attached to {}", uuid).into());
                    return false;
                }
                
                if let Some(ws) = &self.ws {
                    let msg = ClientMessage::AttachTTY { uuid };
                    if let Ok(data) = serde_cbor::to_vec(&msg) {
                        let _ = ws.send_with_u8_array(&data);
                        web_sys::console::log_1(&format!("🔌 Attaching TTY to {}", uuid).into());
                        
                        // Initialize terminal after TTY is attached
                        ctx.link().send_message(Msg::InitTerminal(uuid));
                    }
                }
                false
            }
            
            Msg::InitTerminal(uuid) => {
                // Initialize xterm.js terminal
                let link = ctx.link().clone();
                let uuid_for_input = uuid.clone();
                // Get any buffered data before the closure
                let buffered_data = self.tty_buffer.remove(&uuid);
                // Small delay needed for DOM to be ready
                gloo::timers::callback::Timeout::new(50, move || {
                            let terminal_id = format!("xterm-{}", uuid);
                            let init_script = format!(r#"
                                if (!window.terminals) {{
                                    window.terminals = {{}};
                                }}
                                
                                if (!window.ttyHandlers) {{
                                    window.ttyHandlers = {{}};
                                }}
                                
                                // Clean up any existing terminal for this app
                                if (window.terminals['{}']) {{
                                    console.log('🧹 Disposing existing terminal');
                                    window.terminals['{}'].dispose();
                                    delete window.terminals['{}'];
                                }}
                                
                                // Remove ALL old event handlers to prevent duplicates
                                if (window.ttyHandlers) {{
                                    for (const [id, handler] of Object.entries(window.ttyHandlers)) {{
                                        window.removeEventListener('ttyinput', handler);
                                        console.log(`🧹 Removed ttyinput handler for ${{id}}`);
                                    }}
                                    window.ttyHandlers = {{}};
                                }}
                                
                                const termElement = document.getElementById('{}');
                                if (termElement && window.Terminal) {{
                                    // Create fresh terminal instance
                                    const term = new Terminal({{
                                        theme: {{
                                            background: '#0A0A0A',
                                            foreground: '#00FF41',
                                            cursor: '#00FF41',
                                            cursorAccent: '#0A0A0A',
                                            selection: 'rgba(0, 255, 65, 0.3)',
                                            brightGreen: '#33FF00',
                                            brightCyan: '#00FFFF',
                                        }},
                                        fontFamily: '"Source Code Pro", "Noto Color Emoji", "Apple Color Emoji", "Segoe UI Emoji", "Ubuntu Mono", "Space Mono", "Courier Prime", monospace',
                                        fontSize: 15,
                                        fontWeight: '700',
                                        fontWeightBold: '900',
                                        letterSpacing: 0,
                                        lineHeight: 1.2,
                                        cursorBlink: true,
                                        cursorStyle: 'block',
                                        convertEol: true,  // Convert \\n to \\r\\n
                                        allowProposedApi: true,  // Enable proposed APIs
                                        unicode11: true,  // Full Unicode 11 support
                                        fontVariantLigatures: 'none',  // NO LIGATURES!!!
                                        cols: 80,  // Standard terminal width
                                        rows: 24,  // Standard terminal height
                                        scrollback: 1000,  // Keep history
                                        wordSeparator: ' ()[]{{}}\\t',  // Word boundary chars
                                    }});
                                    
                                    // Open terminal in element
                                    term.open(termElement);
                                    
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
                                    
                                    // Store terminal instance
                                    window.terminals['{}'] = term;
                                    
                                    // Handle input - send ALL input including arrow keys to server
                                    term.onData((data) => {{
                                        // Send all data including escape sequences for arrow keys
                                        window.ttyInput = data;
                                        window.ttyInputUuid = '{}';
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
                                    
                                    // Terminal is ready - output will come from server
                                    
                                    console.log('✅ Terminal initialized for {}');
                                }}
                            "#, uuid, uuid, uuid, terminal_id, uuid, uuid_for_input, uuid_for_input, uuid);
                            
                            let _ = eval(&init_script);
                            
                            // Flush any buffered TTY output after terminal init  
                            // Wait a bit for terminal to be fully ready
                            gloo::timers::callback::Timeout::new(50, move || {
                                if let Some(buffer_data) = buffered_data {
                                    web_sys::console::log_1(&format!("📤 Flushing {} buffered TTY messages for {}", buffer_data.len(), uuid).into());
                                    for data in buffer_data {
                                        let encoded = base64::encode(&data);
                                        let flush_script = format!(r#"
                                            if (window.terminals && window.terminals['{}']) {{
                                                const term = window.terminals['{}'];
                                                const binaryString = atob('{}');
                                                // Convert binary string to Uint8Array
                                                const bytes = new Uint8Array(binaryString.length);
                                                for (let i = 0; i < binaryString.length; i++) {{
                                                    bytes[i] = binaryString.charCodeAt(i);
                                                }}
                                                // Decode UTF-8 bytes to string
                                                const decoder = new TextDecoder('utf-8');
                                                const text = decoder.decode(bytes);
                                                term.write(text);
                                            }}
                                        "#, uuid, uuid, encoded);
                                        let _ = eval(&flush_script);
                                    }
                                }
                            }).forget();
                            
                            // Set up input handler with UUID filtering
                            // Store it globally so we can remove it later
                            let handler_script = format!(r#"
                                // Create the actual handler function
                                const handler = function(e) {{
                                    if (window.ttyInputUuid === '{}') {{
                                        // This event is for our terminal, trigger Rust handler
                                        window.rustTtyHandler = true;
                                        window.rustTtyHandlerUuid = '{}';
                                    }}
                                }};
                                
                                // Store handler reference for cleanup
                                window.ttyHandlers['{}'] = handler;
                                
                                // Add event listener
                                window.addEventListener('ttyinput', handler);
                                
                                console.log('📡 Added ttyinput handler for {}');
                            "#, uuid_for_input, uuid_for_input, uuid_for_input, uuid_for_input);
                            let _ = eval(&handler_script);
                            
                            // Set up Rust-side handler that checks the flag
                            let closure = Closure::wrap(Box::new(move |_: web_sys::Event| {
                                if let Some(window) = web_sys::window() {
                                    let flag = js_sys::Reflect::get(&window, &"rustTtyHandler".into()).unwrap();
                                    if flag.as_bool().unwrap_or(false) {
                                        let handler_uuid = js_sys::Reflect::get(&window, &"rustTtyHandlerUuid".into()).unwrap();
                                        if let Some(handler_uuid_str) = handler_uuid.as_string() {
                                            if handler_uuid_str == uuid_for_input.to_string() {
                                                // Reset flag
                                                let _ = js_sys::Reflect::set(&window, &"rustTtyHandler".into(), &false.into());
                                                
                                                // Get input data
                                                let input = js_sys::Reflect::get(&window, &"ttyInput".into()).unwrap();
                                                let input_str = input.as_string().unwrap_or_default();
                                                let input_bytes = input_str.as_bytes().to_vec();
                                                link.send_message(Msg::TTYInput(uuid_for_input, input_bytes));
                                            }
                                        }
                                    }
                                }
                            }) as Box<dyn FnMut(_)>);
                            
                            if let Some(window) = web_sys::window() {
                                let _ = window.add_event_listener_with_callback(
                                    "ttyinput",
                                    closure.as_ref().unchecked_ref()
                                );
                            }
                            closure.forget();
                        }).forget();
                false
            }

            Msg::DetachTTY(uuid) => {
                if let Some(ws) = &self.ws {
                    let msg = ClientMessage::DetachTTY { uuid };
                    if let Ok(data) = serde_cbor::to_vec(&msg) {
                        let _ = ws.send_with_u8_array(&data);
                        web_sys::console::log_1(&format!("🔌 Detaching TTY from {}", uuid).into());
                        
                        // Clean up xterm.js instance
                        let cleanup_script = format!(r#"
                            if (window.terminals && window.terminals['{}']) {{
                                const term = window.terminals['{}'];
                                term.dispose();
                                delete window.terminals['{}'];
                                console.log('🔌 Terminal disposed for {}');
                            }}
                        "#, uuid, uuid, uuid, uuid);
                        
                        let _ = eval(&cleanup_script);
                    }
                }
                self.tty_attached.clear();
                false
            }

            Msg::TTYInput(uuid, data) => {
                if let Some(ws) = &self.ws {
                    let msg = ClientMessage::TTYInput { uuid, data };
                    if let Ok(cbor_data) = serde_cbor::to_vec(&msg) {
                        let _ = ws.send_with_u8_array(&cbor_data);
                    }
                }
                false
            }

            Msg::TTYOutputReceived(uuid, data) => {
                // Check if terminal is ready
                let terminal_ready = {
                    let check_script = format!(r#"
                        !!(window.terminals && window.terminals['{}'])
                    "#, uuid);
                    
                    let result = eval(&check_script);
                    result.as_bool().unwrap_or(false)
                };
                
                if terminal_ready {
                    // Write output to xterm.js terminal using base64 to preserve bytes
                    let encoded = base64::encode(&data);
                    let write_script = format!(r#"
                        if (window.terminals && window.terminals['{}']) {{
                            const term = window.terminals['{}'];
                            // Decode base64 and write raw bytes
                            const binaryString = atob('{}');
                            // Convert binary string to Uint8Array
                            const bytes = new Uint8Array(binaryString.length);
                            for (let i = 0; i < binaryString.length; i++) {{
                                bytes[i] = binaryString.charCodeAt(i);
                            }}
                            // Decode UTF-8 bytes to string
                            const decoder = new TextDecoder('utf-8');
                            const text = decoder.decode(bytes);
                            term.write(text);
                        }}
                    "#, uuid, uuid, encoded);
                    let _ = eval(&write_script);
                } else {
                    // Buffer the output until terminal is ready
                    web_sys::console::log_1(&format!("📦 Buffering TTY output for {} ({} bytes)", uuid, data.len()).into());
                    self.tty_buffer.entry(uuid).or_insert_with(Vec::new).push(data);
                }
                
                false
            }
            
            Msg::StopApp(uuid) => {
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::StopApp { uuid }));
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::UnsubscribeFromApp { uuid }));
                false
            }

            Msg::DeleteApp(uuid) => {
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::DeleteApp { uuid }));
                self.terminal_outputs.remove(&uuid);
                true
            }

            Msg::UpdateApp(uuid) => {
                self.updating_app = Some(uuid);
                self.show_upload = true;
                true
            }

            Msg::ToggleUpdate(uuid) => {
                if self.updating_app == Some(uuid) {
                    self.updating_app = None;
                } else {
                    self.updating_app = Some(uuid);
                    self.show_upload = true;
                }
                true
            }

            Msg::FileDropped(file) => {
                let file_name = file.name();
                let reader = FileReader::new().unwrap();

                let link = ctx.link().clone();
                let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                    let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                    if let Ok(result) = reader.result() {
                        if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                            let array = js_sys::Uint8Array::new(&array_buffer);
                            let bytes = array.to_vec();
                            link.send_message(Msg::FileLoaded(bytes, file_name.clone()));
                        }
                    }
                }) as Box<dyn FnMut(web_sys::Event)>);

                reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                reader.read_as_array_buffer(&file).unwrap();
                onload.forget();

                false
            }

            Msg::FileLoaded(content, name) => {
                // Set uploading state
                self.uploading = true;
                self.show_upload = false;
                
                if let Some(uuid) = self.updating_app {
                    ctx.link()
                        .send_message(Msg::SendMessage(ClientMessage::UpdateApp { uuid, wasm: content }));
                    self.updating_app = None;
                } else {
                    // Check file type
                    if name.ends_with(".py") {
                        // Get current active RunGroup
                        let active_group = if let Some(selected) = &self.selected_group {
                            Some(selected.clone())
                        } else if let Some(app_uuid) = self.selected_app {
                            self.apps.iter()
                                .find(|a| a.metadata.uuid == app_uuid)
                                .map(|a| a.metadata.run_group.clone())
                        } else {
                            None
                        };
                        
                        // Send as Python app
                        ctx.link()
                            .send_message(Msg::SendMessage(ClientMessage::AddPythonApp {
                                script_name: name,
                                script_content: content,
                                run_group: active_group,
                            }));
                    } else if name.ends_with(".wasm") {
                        // Send as WASM app
                        let mut meta = AppMetadata::new(
                            name.replace(".wasm", ""),
                            "1.0.0".to_string(),
                            "User".to_string(),
                            "Uploaded WASM app".to_string(),
                        );
                        
                        // Use current active RunGroup for new app
                        let active_group = if let Some(selected) = &self.selected_group {
                            selected.clone()
                        } else if let Some(app_uuid) = self.selected_app {
                            self.apps.iter()
                                .find(|a| a.metadata.uuid == app_uuid)
                                .map(|a| a.metadata.run_group.clone())
                                .unwrap_or_else(|| "~SYS".to_string())
                        } else {
                            "~SYS".to_string()
                        };
                        meta.run_group = active_group;
                        
                        ctx.link()
                            .send_message(Msg::SendMessage(ClientMessage::AddApp { meta, wasm: content }));
                    } else {
                        // Unsupported file type
                        self.error_message = Some(format!("Unsupported file type: {}. Please upload .wasm or .py files.", name));
                        self.uploading = false;
                    }
                }
                true
            }

            Msg::ToggleUpload => {
                self.show_upload = !self.show_upload;
                true
            }

            // File management
            Msg::RefreshFiles(uuid) => {
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                false
            }

            Msg::ShowFile(uuid, filename) => {
                // Set viewing state and request file
                self.viewing_file = Some((uuid, filename.clone(), String::new()));
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::DownloadFile {
                        uuid,
                        filename,
                    }));
                true
            }

            Msg::CloseFileViewer => {
                self.viewing_file = None;
                true
            }

            Msg::UploadFileToApp(uuid, file) => {
                let file_name = file.name();
                let reader = FileReader::new().unwrap();

                let link = ctx.link().clone();
                let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                    let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                    if let Ok(result) = reader.result() {
                        if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                            let array = js_sys::Uint8Array::new(&array_buffer);
                            let bytes = array.to_vec();
                            link.send_message(Msg::FileUploadedToApp(
                                uuid,
                                file_name.clone(),
                                bytes,
                            ));
                        }
                    }
                }) as Box<dyn FnMut(web_sys::Event)>);

                reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                reader.read_as_array_buffer(&file).unwrap();
                onload.forget();

                false
            }

            Msg::FileUploadedToApp(uuid, filename, data) => {
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::UploadFile {
                        uuid,
                        filename,
                        data,
                    }));
                false
            }

            Msg::DownloadFile(uuid, filename) => {
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::DownloadFile {
                        uuid,
                        filename,
                    }));
                false
            }

            Msg::DeleteStorageFile(uuid, filename) => {
                ctx.link()
                    .send_message(Msg::SendMessage(ClientMessage::DeleteFile {
                        uuid,
                        filename,
                    }));
                false
            }
            
            // RunGroups
            Msg::ListRunGroups => {
                ctx.link().send_message(Msg::SendMessage(ClientMessage::ListRunGroups));
                false
            }
            
            Msg::SetRunGroup(uuid, group) => {
                // Update local app metadata immediately for responsive UI
                if let Some(app) = self.apps.iter_mut().find(|a| a.metadata.uuid == uuid) {
                    app.metadata.run_group = group.clone();
                }
                
                // Send update to server
                ctx.link().send_message(Msg::SendMessage(ClientMessage::SetRunGroup { 
                    uuid, 
                    group 
                }));
                
                // Request fresh RunGroup list to update counts
                ctx.link().send_message(Msg::ListRunGroups);
                
                true // Re-render to show the change
            }
            
            Msg::SelectRunGroup(group) => {
                // Toggle the group selection
                if self.selected_group.as_ref() == Some(&group) {
                    self.selected_group = None; // Deselect if clicking same group
                } else {
                    self.selected_group = Some(group); // This overrides app-based filtering
                }
                true
            }
            
            Msg::RunGroupsReceived(groups) => {
                self.run_groups = groups;
                true
            }
            
            Msg::AppKilledNotification(_killed_uuid, _started_uuid, group) => {
                // Could show a toast notification here
                web_sys::console::log_1(&format!("💀 Auto-kill in group {}", group).into());
                // Request fresh app list to update UI
                ctx.link().send_message(Msg::SendMessage(ClientMessage::ListApps));
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let selected_app = self
            .selected_app
            .and_then(|uuid| self.apps.iter().find(|a| a.metadata.uuid == uuid))
            .or_else(|| self.apps.first());

        html! {
            <div style="display: flex; flex-direction: column; height: 100vh; background: var(--void-black); color: var(--text-primary); overflow: hidden;">
                // Top Bar
                <div style="height: 40px; background: var(--terminal-gray); border-bottom: 1px solid var(--grid-lines); display: flex; align-items: center; justify-content: space-between; padding: 0 1rem;">
                    <div style="display: flex; align-items: center; gap: 1rem;">
                        <span class="neon-text" style="color: var(--cyber-cyan); font-weight: 800; font-size: 1.2rem;">
                            {"UNIC0RN_v4.2.0"}
                        </span>
                        <div style="background: var(--matrix-green); padding: 2px 8px; font-size: 0.75rem; color: black; font-weight: 600;">
                            {"▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓"}
                        </div>
                    </div>
                    <div style="display: flex; align-items: center; gap: 1rem;">
                        <span style="color: var(--matrix-green); font-size: 0.875rem;">
                            {"[SYSTEM::ONLINE]"}
                        </span>
                        <span style="color: var(--cyber-cyan); font-size: 0.875rem;">
                            {if self.connected { "[⚡CONNECTED]" } else { "[⚠ DISCONNECTED]" }}
                        </span>
                    </div>
                </div>

                // Main Layout - 3 panels
                <div style="flex: 1; display: flex; overflow: hidden;">
                    // Left Panel - App Matrix
                    <div class="cyber-panel" style="width: 300px; display: flex; flex-direction: column; border-right: 1px solid var(--grid-lines);">
                        <div style="padding: 0.5rem; border-bottom: 1px solid var(--grid-lines); background: rgba(0,255,255,0.05);">
                            <div style="color: var(--cyber-cyan); font-weight: 600; text-align: center; padding: 2px;">
                                {"◢ LAUNCHPAD ◣"}
                            </div>
                        </div>
                        <div style="padding: 0.5rem;">
                            // RunGroup buttons
                            <div style="display: flex; gap: 0.25rem; margin-bottom: 0.5rem;">
                                {for self.run_groups.iter().map(|group| {
                                    let group_name = group.name.clone();
                                    // Priority: manual selection > selected app's RunGroup
                                    let is_selected = if let Some(selected) = &self.selected_group {
                                        selected == &group_name
                                    } else if let Some(app_uuid) = self.selected_app {
                                        self.apps.iter()
                                            .find(|a| a.metadata.uuid == app_uuid)
                                            .map(|a| &a.metadata.run_group == &group_name)
                                            .unwrap_or(false)
                                    } else {
                                        false
                                    };
                                    let group_for_click = group_name.clone();
                                    let count_text = if let Some(max) = group.max_parallel {
                                        format!("{}/{}", group.running_count, max)
                                    } else {
                                        format!("{}/∞", group.running_count)
                                    };
                                    html! {
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::SelectRunGroup(group_for_click.clone()))}
                                            class="cyber-btn"
                                            style={format!(
                                                "flex: 1; padding: 0.25rem; font-size: 0.65rem; white-space: nowrap; overflow: hidden; {}",
                                                if is_selected {
                                                    "border-color: var(--cyber-pink); color: var(--cyber-pink); box-shadow: 0 0 10px var(--cyber-pink);"
                                                } else {
                                                    ""
                                                }
                                            )}
                                            title={format!("{} ({})", group.description, count_text)}
                                        >
                                            {group_name.clone()}
                                        </button>
                                    }
                                })}
                            </div>
                            <button
                                onclick={ctx.link().callback(|_| Msg::ToggleUpload)}
                                class="cyber-btn"
                                style="width: 100%; margin-bottom: 0.5rem; text-align: left; padding-left: 1rem;"
                            >
                                {"[+] NEW APP"}
                            </button>
                        </div>
                        <div style="flex: 1; overflow-y: auto; padding: 0.5rem;">
                            {for self.apps.iter()
                                .filter(|app| {
                                    // Filter by active button's RunGroup (priority: manual > app-based)
                                    let active_group = if let Some(selected) = &self.selected_group {
                                        Some(selected.clone())
                                    } else if let Some(app_uuid) = self.selected_app {
                                        self.apps.iter()
                                            .find(|a| a.metadata.uuid == app_uuid)
                                            .map(|a| a.metadata.run_group.clone())
                                    } else {
                                        None
                                    };
                                    
                                    if let Some(group) = active_group {
                                        &app.metadata.run_group == &group
                                    } else {
                                        true // Show all if no group selected
                                    }
                                })
                                .map(|app| self.render_app_item(ctx, app))
                            }
                        </div>
                        <div style="padding: 0.5rem; border-top: 1px solid var(--grid-lines); color: var(--text-muted); font-size: 0.875rem;">
                            {{
                                // Get active group (same logic as filter)
                                let active_group = if let Some(selected) = &self.selected_group {
                                    Some(selected.clone())
                                } else if let Some(app_uuid) = self.selected_app {
                                    self.apps.iter()
                                        .find(|a| a.metadata.uuid == app_uuid)
                                        .map(|a| a.metadata.run_group.clone())
                                } else {
                                    None
                                };
                                
                                if let Some(group_name) = active_group {
                                    let apps_in_group = self.apps.iter()
                                        .filter(|a| a.metadata.run_group == group_name)
                                        .count();
                                    let running_in_group = self.apps.iter()
                                        .filter(|a| a.metadata.run_group == group_name && matches!(a.status, AppStatus::Running{..}))
                                        .count();
                                    
                                    if let Some(group) = self.run_groups.iter().find(|g| g.name == group_name) {
                                        if let Some(max) = group.max_parallel {
                                            format!("[RUNNING {}/{}, MAX: {}]", running_in_group, apps_in_group, max)
                                        } else {
                                            format!("[RUNNING {}/{}]", running_in_group, apps_in_group)
                                        }
                                    } else {
                                        format!("[RUNNING {}/{}]", running_in_group, apps_in_group)
                                    }
                                } else {
                                    format!("[RUNNING {}/{}]",
                                        self.apps.iter().filter(|a| matches!(a.status, AppStatus::Running{..})).count(),
                                        self.apps.len()
                                    )
                                }
                            }}
                        </div>
                    </div>

                    // Center Panel - Terminal Output
                    <div class="cyber-panel" style="flex: 1; display: flex; flex-direction: column;">
                        <div style="padding: 0.5rem; border-bottom: 1px solid var(--grid-lines); background: rgba(0,255,65,0.05); display: flex; justify-content: space-between; align-items: center;">
                            <div style="color: var(--matrix-green); font-weight: 600;">
                                {if let Some(app) = selected_app {
                                    format!("◢ {} ◣", app.metadata.about.name.to_uppercase())
                                } else {
                                    "◢ TERMINAL_OUTPUT ◣".to_string()
                                }}
                            </div>
                            {if let Some(app) = selected_app {
                                let uuid = app.metadata.uuid;
                                html! {
                                    <button
                                        onclick={ctx.link().callback(move |_| Msg::ClearTerminal(uuid))}
                                        class="cyber-btn"
                                        style="padding: 0.25rem 0.5rem; font-size: 0.75rem; text-align: left;"
                                    >
                                        {"[×] CLEAR"}
                                    </button>
                                }
                            } else {
                                html! {}
                            }}
                        </div>
                        {if let Some(app) = selected_app {
                            self.render_terminal_full(ctx, &app.metadata.uuid)
                        } else {
                            html! {
                                <div style="flex: 1; display: flex; align-items: center; justify-content: center; color: var(--text-muted);">
                                    {"NO APP SELECTED"}
                                </div>
                            }
                        }}
                    </div>

                    // Right Panel - Controls & Files
                    <div class="cyber-panel" style="width: 250px; display: flex; flex-direction: column; border-left: 1px solid var(--grid-lines);">
                        <div style="padding: 0.5rem; border-bottom: 1px solid var(--grid-lines); background: rgba(255,0,127,0.05);">
                            <div style="color: var(--cyber-pink); font-weight: 600; text-align: center; padding: 2px;">
                                {"◢ CONTROLS ◣"}
                            </div>
                        </div>
                        {if let Some(app) = selected_app {
                            self.render_controls(ctx, app)
                        } else {
                            html! {}
                        }}
                    </div>
                </div>

                // Bottom Bar
                <div style="height: 30px; background: var(--terminal-gray); border-top: 1px solid var(--grid-lines); display: flex; align-items: center; justify-content: center; gap: 2rem; font-size: 0.75rem; color: var(--text-muted);">
                    <span>{"VIBEC0RE::ENGAGED"}</span>
                    <span style="color: var(--cyber-pink);">{"│"}</span>
                    <span>{"SHIP > PLAN"}</span>
                    <span style="color: var(--cyber-cyan);">{"│"}</span>
                    <span>{"CODE::CHEAP"}</span>
                    <span style="color: var(--matrix-green);">{"│"}</span>
                    <span>{"IDEAS::EXPENSIVE"}</span>
                    <span style="color: var(--warning-amber);">{"│"}</span>
                    <span>{"v4.2.0"}</span>
                </div>

                {if self.show_upload {
                    self.render_upload_modal(ctx)
                } else {
                    html! {}
                }}
                
                {if self.uploading {
                    self.render_uploading_spinner()
                } else {
                    html! {}
                }}
                
                {if let Some(error) = &self.error_message {
                    self.render_error_dialog(ctx, error)
                } else {
                    html! {}
                }}

                {self.render_file_viewer(ctx)}
            </div>
        }
    }
}

impl App {
    fn render_tty_terminal(&self, _ctx: &Context<Self>, uuid: &Uuid) -> Html {
        // Always show the terminal div - xterm.js will be initialized when ready
        html! {
            <div class="terminal-container" style="height: 100%; background: var(--void-black); border: 1px solid var(--grid-lines); position: relative;">
                <div 
                    ref={self.terminal_ref.clone()}
                    id={format!("xterm-{}", uuid)}
                    style="height: 100%; width: 100%;"
                />
            </div>
        }
    }

    fn render_app_item(&self, ctx: &Context<Self>, app: &AppInfo) -> Html {
        let uuid = app.metadata.uuid;
        let is_running = matches!(app.status, AppStatus::Running { .. });
        let status_icon = match app.status {
            AppStatus::Running { .. } => "◆",
            AppStatus::Stopped => "◇",
            AppStatus::Crashed { .. } => "⚠",
            _ => "○",
        };
        let status_color = match app.status {
            AppStatus::Running { .. } => "var(--matrix-green)",
            AppStatus::Stopped => "var(--text-muted)",
            AppStatus::Crashed { .. } => "var(--error-red)",
            _ => "var(--warning-amber)",
        };

        let is_selected = self.selected_app == Some(uuid);
        
        html! {
            <div
                style="padding: 0.5rem; border: 1px solid var(--grid-lines); margin-bottom: 0.5rem; cursor: pointer; transition: all 0.2s;"
                class="hover:border-cyan-500"
                onclick={ctx.link().callback(move |_| Msg::SelectApp(uuid))}
            >
                <div style="display: flex; align-items: center; gap: 0.5rem;">
                    <span style={format!("color: {};", status_color)}>{status_icon}</span>
                    <div style="flex: 1;">
                        <div style={format!(
                            "font-weight: 600; {}",
                            if is_selected {
                                "color: var(--cyber-cyan); text-shadow: 0 0 8px var(--cyber-cyan);"
                            } else {
                                ""
                            }
                        )}>
                            {&app.metadata.about.name}
                            {if matches!(app.metadata.runtime_type, RuntimeType::PythonScript) {
                                html! { <span style="color: #FFD700; margin-left: 0.5rem;">{"🐍"}</span> }
                            } else {
                                html! {}
                            }}
                        </div>
                        <div style="font-size: 0.75rem; color: var(--text-muted);">
                            {format!("by {}", &app.metadata.about.author)}
                        </div>
                    </div>
                    <div style="font-size: 0.65rem; color: var(--text-muted); text-align: right;">
                        {match &app.status {
                            AppStatus::Running { .. } => "[RUNNING]",
                            AppStatus::Stopped => "[STOPPED]",
                            AppStatus::Crashed { .. } => "[CRASHED]",
                            _ => "[UNKNOWN]",
                        }}
                        {if let Some(metrics) = self.app_metrics.get(&uuid) {
                            let runtime_secs = metrics.wall_time_ms / 1000;
                            let runtime_str = if runtime_secs < 60 {
                                format!("{}s", runtime_secs)
                            } else if runtime_secs < 3600 {
                                format!("{}m{}s", runtime_secs / 60, runtime_secs % 60)
                            } else {
                                format!("{}h{}m", runtime_secs / 3600, (runtime_secs % 3600) / 60)
                            };
                            html! {
                                <div style="color: var(--matrix-green); margin-top: 0.25rem; font-size: 0.6rem;">
                                    {format!("MEM: {:.1}M", metrics.memory_bytes as f64 / 1_048_576.0)}
                                    <br/>
                                    {format!("TIME: {}", runtime_str)}
                                </div>
                            }
                        } else {
                            html! {}
                        }}
                    </div>
                </div>
            </div>
        }
    }

    fn render_terminal_full(&self, ctx: &Context<Self>, uuid: &Uuid) -> Html {
        // Always render TTY terminal view
        self.render_tty_terminal(ctx, uuid)
    }

    fn render_controls(&self, ctx: &Context<Self>, app: &AppInfo) -> Html {
        let uuid = app.metadata.uuid;
        let is_running = matches!(app.status, AppStatus::Running { .. });
        let files = self.app_files.get(&uuid).cloned().unwrap_or_default();

        html! {
            <>
                <div style="padding: 0.5rem; display: flex; flex-direction: column; gap: 0.5rem;">
                    {if is_running {
                        html! {
                            <>
                                <button
                                    onclick={ctx.link().callback(move |_| Msg::StopApp(uuid))}
                                    class="cyber-btn danger"
                                    style="text-align: left; padding-left: 1rem;"
                                >
                                    {"[■] STOP"}
                                </button>
                            </>
                        }
                    } else {
                        html! {
                            <>
                                <button
                                    onclick={ctx.link().callback(move |_| Msg::StartApp(uuid))}
                                    class="cyber-btn running"
                                    style="text-align: left; padding-left: 1rem;"
                                >
                                    {"[▶] RUN"}
                                </button>
                                {if !matches!(app.metadata.runtime_type, RuntimeType::PythonScript) {
                                    html! {
                                        <label
                                            class="cyber-btn"
                                            style="cursor: pointer; text-align: left; padding-left: 1rem; display: inline-block;"
                                        >
                                            {"[⚡] UPDATE"}
                                            <input
                                                type="file"
                                                accept=".wasm"
                                                style="display: none;"
                                                onchange={
                                                    let link = ctx.link().clone();
                                                    move |e: Event| {
                                                        let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
                                                        if let Some(files) = input.files() {
                                                            if let Some(file) = files.item(0) {
                                                                link.send_message(Msg::UpdateApp(uuid));
                                                                link.send_message(Msg::FileDropped(file));
                                                            }
                                                        }
                                                    }
                                                }
                                            />
                                        </label>
                                    }
                                } else {
                                    html! {}
                                }}
                                <button
                                    onclick={ctx.link().callback(move |_| {
                                        if web_sys::window().unwrap().confirm_with_message("D3L3T3 TH1S 4PP F0R3V3R?").unwrap_or(false) {
                                            Msg::DeleteApp(uuid)
                                        } else {
                                            Msg::RefreshApps
                                        }
                                    })}
                                    class="cyber-btn danger"
                                    style="text-align: left; padding-left: 1rem;"
                                >
                                    {"[🗑] DELETE"}
                                </button>
                            </>
                        }
                    }}
                    
                    // RunGroup dropdown
                    <div style="margin-top: 0.5rem; padding-top: 0.5rem; border-top: 1px solid var(--grid-lines);">
                        <label style="display: block; color: var(--text-muted); font-size: 0.75rem; margin-bottom: 0.25rem;">
                            {"RUNGROUP:"}
                        </label>
                        <select
                            key={format!("{}-{}", app.metadata.uuid, app.metadata.run_group)}
                            class="cyber-btn"
                            style="width: 100%; padding: 0.25rem; background: var(--terminal-gray); border: 1px solid var(--grid-lines); color: var(--text-primary);"
                            value={app.metadata.run_group.clone()}
                            onchange={
                                let uuid = app.metadata.uuid;
                                ctx.link().callback(move |e: Event| {
                                    let select = e.target().unwrap().dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                    let group = select.value();
                                    Msg::SetRunGroup(uuid, group)
                                })
                            }
                        >
                            {for self.run_groups.iter().map(|group| {
                                let selected = &app.metadata.run_group == &group.name;
                                html! {
                                    <option value={group.name.clone()} selected={selected}>
                                        {&group.name}
                                    </option>
                                }
                            })}
                        </select>
                    </div>
                </div>

                <div style="border-top: 1px solid var(--grid-lines); margin-top: 0.5rem;">
                    <div style="padding: 0.5rem; display: flex; justify-content: space-between; align-items: center;">
                        <span style="font-weight: 600; color: var(--cyber-cyan);">{"FILES:"}</span>
                        <label class="cyber-btn" style="padding: 0.25rem 0.5rem; font-size: 0.75rem; cursor: pointer; text-align: left; display: inline-block;">
                            {"[+] UPLOAD"}
                            <input
                                type="file"
                                style="display: none;"
                                onchange={ctx.link().callback(move |e: Event| {
                                    let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
                                    if let Some(files) = input.files() {
                                        if let Some(file) = files.item(0) {
                                            return Msg::UploadFileToApp(uuid, file);
                                        }
                                    }
                                    Msg::RefreshFiles(uuid)
                                })}
                            />
                        </label>
                    </div>
                    <div style="max-height: 200px; overflow-y: auto;">
                        {if files.is_empty() {
                            html! {
                                <div style="padding: 0.5rem; color: var(--text-muted); font-size: 0.875rem;">
                                    {"No files"}
                                </div>
                            }
                        } else {
                            html! {
                                <div style="padding: 0 0.5rem;">
                                    {for files.iter().map(|file| {
                                        let size = format_file_size(file.size);
                                        let filename = file.name.clone();
                                        let filename_show = filename.clone();
                                        let filename_dl = filename.clone();
                                        let filename_del = filename.clone();

                                        html! {
                                            <div style="padding: 0.25rem 0; border-bottom: 1px solid var(--void-black);">
                                                <div style="display: flex; justify-content: space-between; align-items: center; font-size: 0.75rem;">
                                                    <span style="color: var(--text-primary); flex: 1;">
                                                        {"📄 "}{&file.name}
                                                    </span>
                                                    <span style="color: var(--text-muted); margin-right: 0.5rem;">
                                                        {size}
                                                    </span>
                                                </div>
                                                <div style="display: flex; gap: 0.25rem; margin-top: 0.25rem;">
                                                    <button
                                                        onclick={ctx.link().callback(move |_| Msg::ShowFile(uuid, filename_show.clone()))}
                                                        style="padding: 0.125rem 0.25rem; font-size: 0.65rem; background: var(--void-black); border: 1px solid var(--grid-lines); color: var(--matrix-green); cursor: pointer;"
                                                        class="hover:border-green-500 hover:text-green-400"
                                                    >
                                                        {"SHOW"}
                                                    </button>
                                                    <button
                                                        onclick={ctx.link().callback(move |_| Msg::DownloadFile(uuid, filename_dl.clone()))}
                                                        style="padding: 0.125rem 0.25rem; font-size: 0.65rem; background: var(--void-black); border: 1px solid var(--grid-lines); color: var(--cyber-cyan); cursor: pointer;"
                                                        class="hover:border-cyan-500 hover:text-cyan-400"
                                                    >
                                                        {"SAVE"}
                                                    </button>
                                                    <button
                                                        onclick={ctx.link().callback(move |_| {
                                                            if web_sys::window().unwrap().confirm_with_message(&format!("D3L3T3 F1L3 {}?", &filename_del)).unwrap_or(false) {
                                                                Msg::DeleteStorageFile(uuid, filename_del.clone())
                                                            } else {
                                                                Msg::RefreshFiles(uuid)
                                                            }
                                                        })}
                                                        style="padding: 0.125rem 0.25rem; font-size: 0.65rem; background: var(--void-black); border: 1px solid var(--grid-lines); color: var(--error-red); cursor: pointer;"
                                                        class="hover:border-red-500 hover:text-red-400"
                                                    >
                                                        {"D3L"}
                                                    </button>
                                                </div>
                                            </div>
                                        }
                                    })}
                                </div>
                            }
                        }}
                    </div>
                </div>

                <div style="border-top: 1px solid var(--grid-lines); margin-top: auto; padding: 0.5rem;">
                    <div style="font-weight: 600; color: var(--cyber-pink); margin-bottom: 0.5rem;">
                        {"[APP SUMMARY]"}
                    </div>
                    <div style="font-size: 0.65rem; font-family: monospace; color: var(--text-muted);">
                        {{
                            let app_mem = self.app_metrics.get(&uuid)
                                .map(|m| m.memory_bytes as f64 / 1_048_576.0)
                                .unwrap_or(0.0);
                            let app_cpu = self.app_metrics.get(&uuid)
                                .map(|m| m.cpu_time_ms)
                                .unwrap_or(0);
                            let app_runtime = self.app_metrics.get(&uuid)
                                .map(|m| m.wall_time_ms / 1000)
                                .unwrap_or(0);
                            let app_files = self.app_files.get(&uuid)
                                .map(|f| f.len())
                                .unwrap_or(0);
                            let app_fs_kb = self.app_files.get(&uuid)
                                .map(|files| files.iter().map(|f| f.size).sum::<u64>())
                                .unwrap_or(0) as f64 / 1024.0;

                            let runtime_str = if app_runtime < 60 {
                                format!("{}s", app_runtime)
                            } else if app_runtime < 3600 {
                                format!("{}m {}s", app_runtime / 60, app_runtime % 60)
                            } else {
                                format!("{}h {}m", app_runtime / 3600, (app_runtime % 3600) / 60)
                            };

                            html! {
                                <>
                                    <div style="color: var(--matrix-green);">
                                        {format!("STATUS: {}",
                                            match &app.status {
                                                AppStatus::Running { .. } => "RUNNING",
                                                AppStatus::Stopped => "STOPPED",
                                                _ => "UNKNOWN"
                                            }
                                        )}
                                    </div>
                                    {if is_running {
                                        html! {
                                            <>
                                                <div style="margin-top: 0.25rem;">
                                                    {format!("MEMORY: {:.1} MB", app_mem)}
                                                </div>
                                                <div>
                                                    {format!("CPU TIME: {} ms", app_cpu)}
                                                </div>
                                                <div>
                                                    {format!("RUNTIME: {}", runtime_str)}
                                                </div>
                                            </>
                                        }
                                    } else {
                                        html! {}
                                    }}
                                    <div style="margin-top: 0.25rem;">
                                        {format!("FILES: {} ({:.1} KB)", app_files, app_fs_kb)}
                                    </div>
                                </>
                            }
                        }}
                    </div>
                </div>
            </>
        }
    }

    fn render_uploading_spinner(&self) -> Html {
        html! {
            <div style="position: fixed; inset: 0; background: rgba(0,0,0,0.8); display: flex; align-items: center; justify-content: center; z-index: 1100;">
                <div class="cyber-panel" style="padding: 2rem; text-align: center;">
                    <div class="spinner" style="
                        width: 50px;
                        height: 50px;
                        border: 3px solid var(--grid-lines);
                        border-top: 3px solid var(--cyber-cyan);
                        border-radius: 50%;
                        animation: spin 1s linear infinite;
                        margin: 0 auto 1rem;
                    "></div>
                    <p style="color: var(--cyber-cyan); font-weight: 600;">{"UPLOADING..."}</p>
                    <p style="color: var(--text-muted); font-size: 0.875rem;">{"Processing your app"}</p>
                </div>
            </div>
        }
    }
    
    fn render_error_dialog(&self, ctx: &Context<Self>, error: &str) -> Html {
        html! {
            <div style="position: fixed; inset: 0; background: rgba(0,0,0,0.8); display: flex; align-items: center; justify-content: center; z-index: 1200;">
                <div class="cyber-panel" style="max-width: 500px; padding: 2rem; border: 2px solid var(--error-red);">
                    <div style="display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem;">
                        <span style="color: var(--error-red); font-size: 2rem;">{"⚠"}</span>
                        <h2 style="color: var(--error-red); font-weight: 800;">{"UPLOAD ERROR"}</h2>
                    </div>
                    <p style="color: var(--text-primary); margin-bottom: 1.5rem;">
                        {error}
                    </p>
                    <button
                        onclick={ctx.link().callback(|_| Msg::ClearError)}
                        class="cyber-btn"
                        style="background: var(--error-red); color: white; padding: 0.5rem 1.5rem; text-align: left; padding-left: 1rem;"
                    >
                        {"[×] DISMISS"}
                    </button>
                </div>
            </div>
        }
    }
    
    fn render_upload_modal(&self, ctx: &Context<Self>) -> Html {
        let ondrop = ctx.link().callback(|e: DragEvent| {
            e.prevent_default();

            if let Some(files) = e.data_transfer().and_then(|dt| dt.files()) {
                if let Some(file) = files.item(0) {
                    return Msg::FileDropped(file);
                }
            }
            Msg::ToggleUpload
        });

        let ondragover = Callback::from(|e: DragEvent| {
            e.prevent_default();
        });

        let onchange = ctx.link().callback(|e: Event| {
            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
            if let Some(files) = input.files() {
                if let Some(file) = files.item(0) {
                    return Msg::FileDropped(file);
                }
            }
            Msg::ToggleUpload
        });

        html! {
            <div style="position: fixed; inset: 0; background: rgba(0,0,0,0.8); display: flex; align-items: center; justify-content: center; z-index: 1000;">
                <div class="cyber-panel" style="width: 500px; padding: 2rem;">
                    <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem;">
                        <h2 style="color: var(--cyber-cyan); font-weight: 800;">{"UPLOAD WASM / PYTHON"}</h2>
                        <button
                            onclick={ctx.link().callback(|_| Msg::ToggleUpload)}
                            style="background: none; border: none; color: var(--error-red); font-size: 1.5rem; cursor: pointer;"
                        >
                            {"×"}
                        </button>
                    </div>
                    <label for="file-upload"
                        style="display: block; padding: 3rem; border: 2px dashed var(--cyber-cyan); text-align: center; cursor: pointer; transition: all 0.3s;"
                        ondrop={ondrop}
                        ondragover={ondragover}
                    >
                        <div style="color: var(--cyber-cyan); font-size: 2rem; margin-bottom: 1rem;">
                            {"📦"}
                        </div>
                        <p style="color: var(--text-primary); margin-bottom: 0.5rem;">
                            {"Drop WASM or 🐍 Python file here"}
                        </p>
                        <p style="color: var(--text-muted); font-size: 0.875rem;">
                            {"or click to select"}
                        </p>
                        <input
                            id="file-upload"
                            type="file"
                            accept=".wasm,.py"
                            style="display: none;"
                            onchange={onchange}
                        />
                    </label>
                </div>
            </div>
        }
    }

    fn render_app(&self, ctx: &Context<Self>, app: &AppInfo) -> Html {
        let uuid = app.metadata.uuid;
        let is_running = matches!(app.status, AppStatus::Running { .. });

        html! {
            <div class="bg-gray-800 rounded-lg border border-gray-700">
                <div class="p-6">
                    <div class="flex justify-between items-start mb-4">
                        <div>
                            <h3 class="text-xl font-semibold text-cyan-400">
                                {&app.metadata.about.name}
                                {if matches!(app.metadata.runtime_type, RuntimeType::PythonScript) {
                                    html! { <span style="color: #FFD700; margin-left: 0.5rem;">{"🐍 Python"}</span> }
                                } else {
                                    html! {}
                                }}
                            </h3>
                            <p class="text-gray-400 mt-1">{&app.metadata.about.description}</p>
                            <div class="flex gap-4 mt-2 text-sm text-gray-500">
                                <span>{format!("v{}", app.metadata.about.version)}</span>
                                <span>{format!("by {}", app.metadata.about.author)}</span>
                                {if matches!(app.metadata.runtime_type, RuntimeType::PythonScript) {
                                    if let Some(script) = &app.metadata.script_name {
                                        html! { <span>{format!("📝 {}", script)}</span> }
                                    } else {
                                        html! {}
                                    }
                                } else {
                                    html! {}
                                }}
                            </div>
                        </div>

                        <div class="flex gap-2">
                            {if is_running {
                                let uuid_stop = uuid.clone();
                                html! {
                                    <button
                                        onclick={ctx.link().callback(move |_| Msg::StopApp(uuid_stop.clone()))}
                                        class="px-3 py-1 bg-red-600 hover:bg-red-700 rounded text-sm transition"
                                    >
                                        {"Stop"}
                                    </button>
                                }
                            } else {
                                html! {
                                    <>
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::StartApp(uuid.clone()))}
                                            class="px-3 py-1 bg-green-600 hover:bg-green-700 rounded text-sm transition"
                                        >
                                            {"Start"}
                                        </button>
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::UpdateApp(uuid.clone()))}
                                            class="px-3 py-1 bg-blue-600 hover:bg-blue-700 rounded text-sm transition"
                                        >
                                            {"Update"}
                                        </button>
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::DeleteApp(uuid.clone()))}
                                            class="px-3 py-1 bg-red-600 hover:bg-red-700 rounded text-sm transition"
                                        >
                                            {"Delete"}
                                        </button>
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::RefreshFiles(uuid.clone()))}
                                            class="px-3 py-1 bg-purple-600 hover:bg-purple-700 rounded text-sm transition"
                                        >
                                            {"Refresh Files"}
                                        </button>
                                    </>
                                }
                            }}
                        </div>
                    </div>

                    <div class="flex items-center gap-2">
                        <span class="text-xs text-gray-500">{"Status:"}</span>
                        {self.render_status(&app.status)}
                    </div>
                </div>

                {if is_running {
                    if let Some(metrics) = self.app_metrics.get(&uuid) {
                        html! {
                            <>
                                <div style="border-top: 1px solid var(--grid-lines); padding: 0.5rem; background: var(--void-black); font-family: monospace; font-size: 0.7rem;">
                                    <div style="color: var(--matrix-green); margin-bottom: 0.5rem;">{"[REALTIME METRICS]"}</div>
                                    <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 1rem; margin-bottom: 0.5rem;">
                                        <div>
                                            <div style="color: var(--cyber-cyan);">{"MEMORY"}</div>
                                            <div style="color: var(--success-green);">
                                                {format!("{:.2} MB", metrics.memory_bytes as f64 / 1_048_576.0)}
                                            </div>
                                            <div style="color: var(--text-muted); font-size: 0.6rem;">
                                                {format!("/ {:.0} MB", metrics.memory_limit as f64 / 1_048_576.0)}
                                            </div>
                                        </div>
                                        <div>
                                            <div style="color: var(--cyber-cyan);">{"CPU TIME"}</div>
                                            <div style="color: var(--warning-amber);">
                                                {format!("{} ms", metrics.cpu_time_ms)}
                                            </div>
                                            <div style="color: var(--text-muted); font-size: 0.6rem;">
                                                {format!("({:.1}%)", (metrics.cpu_time_ms as f64 / metrics.wall_time_ms as f64) * 100.0)}
                                            </div>
                                        </div>
                                        <div>
                                            <div style="color: var(--cyber-cyan);">{"RUNTIME"}</div>
                                            <div style="color: var(--matrix-green);">
                                                {{
                                                    let secs = metrics.wall_time_ms / 1000;
                                                    if secs < 60 {
                                                        format!("{}s", secs)
                                                    } else if secs < 3600 {
                                                        format!("{}m {}s", secs / 60, secs % 60)
                                                    } else {
                                                        format!("{}h {}m", secs / 3600, (secs % 3600) / 60)
                                                    }
                                                }}
                                            </div>
                                        </div>
                                    </div>
                                    <div style="border-top: 1px solid var(--grid-lines); padding-top: 0.5rem; display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.5rem;">
                                        <div>
                                            <div style="color: var(--cyber-cyan); font-size: 0.6rem;">{"FS USAGE"}</div>
                                            <div style="color: var(--text-muted); font-size: 0.65rem;">
                                                {{
                                                    let files = self.app_files.get(&uuid).map(|f| f.len()).unwrap_or(0);
                                                    let total_size: u64 = self.app_files.get(&uuid)
                                                        .map(|files| files.iter().map(|f| f.size).sum())
                                                        .unwrap_or(0);
                                                    format!("{} files / {:.1}KB", files, total_size as f64 / 1024.0)
                                                }}
                                            </div>
                                        </div>
                                        <div>
                                            <div style="color: var(--cyber-cyan); font-size: 0.6rem;">{"INSTANCES"}</div>
                                            <div style="color: var(--text-muted); font-size: 0.65rem;">
                                                {format!("{}", metrics.instances)}
                                            </div>
                                        </div>
                                        <div>
                                            <div style="color: var(--cyber-cyan); font-size: 0.6rem;">{"TABLES"}</div>
                                            <div style="color: var(--text-muted); font-size: 0.65rem;">
                                                {format!("{}", metrics.tables)}
                                            </div>
                                        </div>
                                        <div>
                                            <div style="color: var(--cyber-cyan); font-size: 0.6rem;">{"MEMORIES"}</div>
                                            <div style="color: var(--text-muted); font-size: 0.65rem;">
                                                {format!("{}", metrics.memories)}
                                            </div>
                                        </div>
                                    </div>
                                </div>
                                {if self.terminal_outputs.contains_key(&uuid) {
                                    html! {
                                        <div class="border-t border-gray-700">
                                            {self.render_terminal(&uuid)}
                                        </div>
                                    }
                                } else {
                                    html! {}
                                }}
                            </>
                        }
                    } else {
                        html! {
                            <div class="border-t border-gray-700">
                                {self.render_terminal(&uuid)}
                            </div>
                        }
                    }
                } else if self.terminal_outputs.contains_key(&uuid) {
                    html! {
                        <div class="border-t border-gray-700">
                            {self.render_terminal(&uuid)}
                        </div>
                    }
                } else {
                    html! {}
                }}

                // Always show file manager
                <div class="border-t border-gray-700 p-4">
                    {self.render_file_manager(ctx, &uuid)}
                </div>
            </div>
        }
    }

    fn render_status(&self, status: &AppStatus) -> Html {
        let (text, color) = match status {
            AppStatus::Stopped => ("Stopped", "text-gray-500"),
            AppStatus::Starting => ("Starting...", "text-yellow-500"),
            AppStatus::Running { pid, .. } => {
                return html! {
                    <span class="text-green-500 text-xs">
                        {format!("Running (PID: {})", pid)}
                    </span>
                };
            }
            AppStatus::Stopping => ("Stopping...", "text-orange-500"),
            AppStatus::Crashed { error, .. } => {
                return html! {
                    <span class="text-red-500 text-xs" title={error.clone()}>
                        {"Crashed: "}{error}
                    </span>
                };
            }
        };

        html! {
            <span class={format!("text-xs {}", color)}>{text}</span>
        }
    }

    fn render_terminal(&self, uuid: &Uuid) -> Html {
        let output = self.terminal_outputs.get(uuid);

        html! {
            <div class="bg-black p-4 font-mono text-sm text-green-400 max-h-64 overflow-y-auto">
                {if let Some(lines) = output {
                    html! {
                        <div>
                            {for lines.iter().map(|line| html! {
                                <div class="whitespace-pre-wrap">{line}</div>
                            })}
                        </div>
                    }
                } else {
                    html! {
                        <div class="text-gray-600">{"Waiting for output..."}</div>
                    }
                }}
            </div>
        }
    }

    fn render_file_manager(&self, ctx: &Context<Self>, uuid: &Uuid) -> Html {
        let uuid = *uuid;
        let files = self.app_files.get(&uuid).cloned().unwrap_or_default();

        let onchange = ctx.link().callback(move |e: Event| {
            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
            if let Some(files) = input.files() {
                if let Some(file) = files.item(0) {
                    return Msg::UploadFileToApp(uuid, file);
                }
            }
            Msg::RefreshFiles(uuid)
        });

        html! {
            <div class="bg-gray-800 rounded p-4">
                <div class="flex justify-between items-center mb-4">
                    <h4 class="text-lg font-semibold text-cyan-400">{"📁 Storage Files"}</h4>
                    <label class="px-3 py-1 bg-green-600 hover:bg-green-700 rounded text-sm cursor-pointer transition">
                        {"Upload File"}
                        <input
                            type="file"
                            class="hidden"
                            onchange={onchange}
                        />
                    </label>
                </div>

                {if files.is_empty() {
                    html! {
                        <p class="text-gray-500 text-center py-4">{"No files in storage"}</p>
                    }
                } else {
                    html! {
                        <div class="space-y-2">
                            {for files.iter().map(|file| {
                                let filename = file.name.clone();
                                let filename_dl = filename.clone();
                                let filename_del = filename.clone();
                                let size = format_file_size(file.size);

                                html! {
                                    <div class="flex justify-between items-center bg-gray-700 rounded p-2">
                                        <div class="flex-1">
                                            <span class="text-sm">{&file.name}</span>
                                            <span class="text-xs text-gray-400 ml-2">{size}</span>
                                        </div>
                                        <div class="flex gap-2">
                                            <button
                                                onclick={ctx.link().callback(move |_| Msg::ShowFile(uuid, filename.clone()))}
                                                class="px-2 py-1 bg-green-600 hover:bg-green-700 rounded text-xs"
                                            >
                                                {"Show"}
                                            </button>
                                            <button
                                                onclick={ctx.link().callback(move |_| Msg::DownloadFile(uuid, filename_dl.clone()))}
                                                class="px-2 py-1 bg-blue-600 hover:bg-blue-700 rounded text-xs"
                                            >
                                                {"Download"}
                                            </button>
                                            <button
                                                onclick={ctx.link().callback(move |_| Msg::DeleteStorageFile(uuid, filename_del.clone()))}
                                                class="px-2 py-1 bg-red-600 hover:bg-red-700 rounded text-xs"
                                            >
                                                {"Delete"}
                                            </button>
                                        </div>
                                    </div>
                                }
                            })}
                        </div>
                    }
                }}
            </div>
        }
    }

    fn render_file_viewer(&self, ctx: &Context<Self>) -> Html {
        if let Some((_uuid, filename, content)) = &self.viewing_file {
            html! {
                <div style="position: fixed; inset: 0; background: rgba(0,0,0,0.9); display: flex; align-items: center; justify-content: center; z-index: 2000;">
                    <div class="cyber-panel" style="width: 90%; max-width: 1000px; height: 80vh; display: flex; flex-direction: column;">
                        <div style="padding: 1rem; border-bottom: 1px solid var(--grid-lines); display: flex; justify-content: space-between; align-items: center; background: rgba(0,255,65,0.05);">
                            <h3 style="color: var(--matrix-green); font-weight: 600;">
                                {format!("📄 FILE_VIEWER :: {}", filename)}
                            </h3>
                            <button
                                onclick={ctx.link().callback(|_| Msg::CloseFileViewer)}
                                style="background: none; border: none; color: var(--error-red); font-size: 1.5rem; cursor: pointer; font-weight: 800;"
                                class="hover:text-red-400"
                            >
                                {"×"}
                            </button>
                        </div>
                        <div style="flex: 1; overflow: auto; padding: 1rem; background: black;">
                            <pre style="font-family: monospace; color: var(--matrix-green); font-size: 0.875rem; white-space: pre-wrap;">
                                {content}
                            </pre>
                        </div>
                    </div>
                </div>
            }
        } else {
            html! {}
        }
    }

    fn render_upload(&self, ctx: &Context<Self>) -> Html {
        let ondrop = ctx.link().callback(|e: DragEvent| {
            e.prevent_default();

            if let Some(files) = e.data_transfer().and_then(|dt| dt.files()) {
                if let Some(file) = files.item(0) {
                    return Msg::FileDropped(file);
                }
            }
            Msg::ToggleUpload
        });

        let ondragover = Callback::from(|e: DragEvent| {
            e.prevent_default();
        });

        let onchange = ctx.link().callback(|e: Event| {
            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
            if let Some(files) = input.files() {
                if let Some(file) = files.item(0) {
                    return Msg::FileDropped(file);
                }
            }
            Msg::ToggleUpload
        });

        html! {
            <div class="mb-8">
                <label for="file-upload"
                    class="block p-8 bg-gray-800 rounded-lg border-2 border-dashed border-gray-600 text-center cursor-pointer hover:bg-gray-750 transition"
                    ondrop={ondrop}
                    ondragover={ondragover}
                >
                    <p class="text-xl mb-2">
                        {if self.updating_app.is_some() {
                            "🔄 Drop WASM file to update app"
                        } else {
                            "📦 Drop WASM or 🐍 Python file here"
                        }}
                    </p>
                    <p class="text-gray-400">
                        {if self.updating_app.is_some() {
                            "Updating existing app"
                        } else {
                            "or click to select file"
                        }}
                    </p>
                    <input
                        id="file-upload"
                        type="file"
                        accept=".wasm"
                        class="hidden"
                        onchange={onchange}
                    />
                </label>
            </div>
        }
    }
}

fn format_file_size(size: u64) -> String {
    if size < 1024 {
        format!("{} B", size)
    } else if size < 1024 * 1024 {
        format!("{:.1} KB", size as f64 / 1024.0)
    } else {
        format!("{:.1} MB", size as f64 / (1024.0 * 1024.0))
    }
}

fn main() {
    yew::Renderer::<AppWrapper>::new().render();
}

#[function_component(AppWrapper)]
fn app_wrapper() -> Html {
    html! {
        <BrowserRouter>
            <App />
        </BrowserRouter>
    }
}
