// Terminal Service - handles all terminal operations
use wasm_bindgen::prelude::*;
use uuid::Uuid;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);
    
    #[wasm_bindgen(catch, js_name = eval)]
    fn eval(s: &str) -> Result<JsValue, JsValue>;
}

pub struct TerminalService;

impl TerminalService {
    pub fn initialize() -> Result<(), String> {
        gloo::console::log!("🚀 Initializing terminal service");
        
        let init_script = r#"
            if (typeof Terminal === 'undefined' || typeof FitAddon === 'undefined') {
                throw new Error('XTerm.js not loaded');
            }
            
            if (!window.mainTerminal) {
                const container = document.getElementById('terminal-container');
                if (!container) {
                    throw new Error('Terminal container not found');
                }
                
                // Create terminal instance
                const term = new Terminal({
                    theme: {
                        background: '#0A0A0A',
                        foreground: '#00FF41',
                        cursor: '#00FF41',
                        cursorAccent: '#0A0A0A',
                        black: '#000000',
                        red: '#FF0040',
                        green: '#00FF41',
                        yellow: '#FFD700',
                        blue: '#00BFFF',
                        magenta: '#FF00FF',
                        cyan: '#00FFFF',
                        white: '#F0F0F0',
                        brightBlack: '#808080',
                        brightRed: '#FF5555',
                        brightGreen: '#50FA7B',
                        brightYellow: '#F1FA8C',
                        brightBlue: '#6272A4',
                        brightMagenta: '#FF79C6',
                        brightCyan: '#8BE9FD',
                        brightWhite: '#FFFFFF'
                    },
                    fontFamily: 'Courier New, monospace',
                    fontSize: 14,
                    cursorBlink: true,
                    cursorStyle: 'block',
                    convertEol: true,
                    scrollback: 10000,
                    bellStyle: 'none'
                });
                
                // Create and attach fit addon
                const fitAddon = new FitAddon.FitAddon();
                term.loadAddon(fitAddon);
                
                // Open terminal in container
                term.open(container);
                fitAddon.fit();
                
                // Store references
                window.mainTerminal = term;
                window.mainTerminalFitAddon = fitAddon;
                
                // Write welcome message
                term.writeln('\x1b[32m🦄 UN1C0RN WEBRUNNER v2.0 - V1B3C0R3 T3RM1N4L\x1b[0m');
                term.writeln('\x1b[36m=====================================\x1b[0m');
                term.writeln('');
                
                // Handle resize
                const resizeObserver = new ResizeObserver(() => {
                    fitAddon.fit();
                });
                resizeObserver.observe(container);
                
                console.log('✅ Terminal initialized successfully');
            }
        "#;
        
        match eval(init_script) {
            Ok(_) => Ok(()),
            Err(e) => {
                let error = format!("Failed to initialize terminal: {:?}", e);
                gloo::console::error!(&error);
                Err(error)
            }
        }
    }
    
    pub fn write_output(data: &[u8]) {
        use base64::Engine;
        let encoded = base64::engine::general_purpose::STANDARD.encode(data);
        let write_script = format!(
            r#"
            if (window.mainTerminal) {{
                const data = Uint8Array.from(atob('{}'), c => c.charCodeAt(0));
                const decoder = new TextDecoder();
                const text = decoder.decode(data);
                window.mainTerminal.write(text);
            }}
            "#,
            encoded
        );
        
        if let Err(e) = eval(&write_script) {
            gloo::console::error!(format!("Failed to write to terminal: {:?}", e));
        }
    }
    
    pub fn clear() {
        let clear_script = r#"
            if (window.mainTerminal) {
                window.mainTerminal.clear();
                window.mainTerminal.reset();
                window.mainTerminal.writeln('\x1b[32m🦄 T3RM1N4L CL34R3D\x1b[0m');
                window.mainTerminal.writeln('');
            }
        "#;
        
        if let Err(e) = eval(clear_script) {
            gloo::console::error!(format!("Failed to clear terminal: {:?}", e));
        }
    }
    
    pub fn attach_to_app(uuid: Uuid) {
        gloo::console::log!(format!("🔗 Attaching terminal to app {}", uuid));
        
        let attach_script = format!(
            r#"
            if (window.mainTerminal) {{
                window.mainTerminal.writeln('\x1b[33m⚡ Attached to app {}\x1b[0m');
                window.mainTerminal.writeln('');
                window.currentAppUuid = '{}';
            }}
            "#,
            uuid, uuid
        );
        
        if let Err(e) = eval(&attach_script) {
            gloo::console::error!(format!("Failed to attach terminal: {:?}", e));
        }
    }
    
    pub fn setup_input_handler<F>(uuid: Uuid, mut handler: F) 
    where
        F: FnMut(Vec<u8>) + 'static
    {
        // This would set up the terminal input handler
        // For now it's a placeholder - the actual implementation 
        // would need to be integrated with the WebSocket context
        gloo::console::log!(format!("📝 Setting up input handler for {}", uuid));
    }
}