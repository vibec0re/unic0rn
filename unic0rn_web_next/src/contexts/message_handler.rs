use unic0rn_data::ServerMessage;
use crate::contexts::{AppAction, TerminalAction, RunGroupAction};
use wasm_bindgen::prelude::*;
use base64::Engine;
use uuid::Uuid;
use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};
use wasm_bindgen::JsCast;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}

// Track INT10H graphics mode state per app
static INT10H_MODE: Lazy<Mutex<HashMap<Uuid, bool>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});

// Buffer for incomplete INT10H sequences per app
static INT10H_BUFFER: Lazy<Mutex<HashMap<Uuid, String>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});

fn is_in_int10h_mode(uuid: &Uuid) -> bool {
    INT10H_MODE.lock().unwrap().get(uuid).copied().unwrap_or(false)
}

fn set_int10h_mode(uuid: Uuid, enabled: bool) {
    INT10H_MODE.lock().unwrap().insert(uuid, enabled);
}

pub fn handle_server_message(
    msg: ServerMessage,
    app_dispatch: &impl Fn(AppAction),
    terminal_dispatch: &impl Fn(TerminalAction),
    rungroup_dispatch: &impl Fn(RunGroupAction),
    ws_dispatch: &impl Fn(crate::contexts::ws_context::WebSocketAction),
    attached_ttys: &std::collections::HashSet<uuid::Uuid>,
    pending_download: &Option<(uuid::Uuid, String)>,
) {
    match msg {
        ServerMessage::AppList(apps) => {
            app_dispatch(AppAction::SetApps(apps));
        }
        ServerMessage::AppStarted { uuid, pid } => {
            gloo::console::log!("App started:", uuid.to_string(), "PID:", pid);
            // Update app status to Running
            app_dispatch(AppAction::UpdateAppStatus(uuid, unic0rn_data::AppStatus::Running { 
                pid,
                started_at: chrono::Utc::now(),
            }));
            
            // Immediately create terminal locally so we can receive output
            // This prevents race condition where TTYOutput arrives before TTYAttached
            terminal_dispatch(TerminalAction::CreateTerminal(uuid));
            
            // Auto-attach TTY for newly started apps
            // This ensures TTY is attached immediately when an app starts
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::SubscribeToApp { uuid }
            ));
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::AttachTTY { uuid }
            ));
            
            // Request fresh app list to ensure we have latest state
            // This is a temporary workaround - ideally server would send full AppInfo
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(unic0rn_data::ClientMessage::ListApps));
        }
        ServerMessage::AppStopped { uuid, reason } => {
            gloo::console::log!("🛑 App stopped:", uuid.to_string(), format!("{:?}", reason));
            
            // Hide INT10H canvas when app stops
            hide_app_canvas(uuid);
            
            // Clear INT10H mode and buffer for this app
            INT10H_MODE.lock().unwrap().remove(&uuid);
            INT10H_BUFFER.lock().unwrap().remove(&uuid);
            
            // Detach terminal locally when app stops
            terminal_dispatch(TerminalAction::DetachTerminal(uuid));
            
            // Also detach TTY on server side so it knows we're no longer attached
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::DetachTTY { uuid }
            ));
            
            // Update app status based on stop reason
            let status = match reason {
                unic0rn_data::StopReason::UserRequested => unic0rn_data::AppStatus::Stopped,
                unic0rn_data::StopReason::Crashed(error) => unic0rn_data::AppStatus::Crashed { 
                    error,
                    crashed_at: chrono::Utc::now(),
                },
                _ => unic0rn_data::AppStatus::Stopped,
            };
            
            // Update the local app status immediately
            app_dispatch(AppAction::UpdateAppStatus(uuid, status));
            
            // Then request fresh app list from server
            // The server should now have the correct stopped status
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(unic0rn_data::ClientMessage::ListApps));
        }
        ServerMessage::StdioOutput { uuid, data, .. } => {
            // StdioOutput received
            // IGNORE StdioOutput when TTY is attached - TTY handles all output
            if !attached_ttys.contains(&uuid) {
                // Processing as non-TTY output
                
                // Parse for INT10H escape sequences
                let output = String::from_utf8_lossy(&data);
                let (terminal_output, canvas_commands) = parse_int10h_sequences(&output, &uuid);
                
                // Process any canvas commands
                for cmd in canvas_commands {
                    handle_canvas_command(&cmd, uuid);
                }
                
                // Write remaining output to terminal
                if !terminal_output.is_empty() {
                    let encoded = base64::engine::general_purpose::STANDARD.encode(terminal_output.as_bytes());
                    let write_script = format!(r#"
                        if (window.terminals && window.terminals['{}']) {{
                            const term = window.terminals['{}'];
                            const bytes = atob('{}');
                            term.write(bytes);
                        }}
                    "#, uuid, uuid, encoded);
                    
                    let _ = eval(&write_script);
                    app_dispatch(AppAction::AppendOutput(uuid, terminal_output));
                }
            }
        }
        ServerMessage::AppAdded { uuid } => {
            gloo::console::log!("🚀 App added:", uuid.to_string());
            
            // Request fresh app list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::ListApps
            ));
            
            // Don't select here - let the router handle it via navigation
            // The app will be selected when the route changes to /app/{uuid}
            
            // Navigate using router (we need to pass navigation through context or use window.history)
            // Since we're in a handler without access to hooks, use browser history API properly
            let nav_uuid = uuid.to_string();
            let js_code = format!(
                "window.history.pushState(null, '', '/app/{}'); window.dispatchEvent(new PopStateEvent('popstate'));", 
                nav_uuid
            );
            eval(&js_code);
        }
        ServerMessage::AppUpdated { uuid } => {
            gloo::console::log!("App updated:", uuid.to_string());
            // Request fresh app list to get the updated state
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::ListApps
            ));
        }
        ServerMessage::AppDeleted { uuid } => {
            gloo::console::log!("🗑️ App deleted:", uuid.to_string());
            
            // Remove from local state
            app_dispatch(AppAction::RemoveApp(uuid));
            
            // Navigate to root if this was the selected app
            // Using history API since we're in a handler without router access
            let js_code = "if (window.location.pathname.includes('/app/')) { 
                window.history.pushState(null, '', '/'); 
                window.dispatchEvent(new PopStateEvent('popstate'));
            }";
            eval(js_code);
            
            // Request fresh app list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::ListApps
            ));
        }
        ServerMessage::MetadataUpdated { uuid } => {
            gloo::console::log!("✨ Metadata updated for app:", uuid.to_string());
            // Request fresh app list to get the updated metadata
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::ListApps
            ));
        }
        ServerMessage::ResourceMetrics { uuid, metrics } => {
            app_dispatch(AppAction::UpdateMetrics(uuid, metrics));
        }
        ServerMessage::FileList { uuid, files } => {
            gloo::console::log!(format!("📂 Received FileList for {}: {} files", uuid, files.len()));
            for file in &files {
                gloo::console::log!(format!("  📄 {} ({} bytes, dir: {})", file.name, file.size, file.is_dir));
            }
            app_dispatch(AppAction::SetAppFiles(uuid, files));
        }
        ServerMessage::FileData { uuid, filename, data } => {
            // Check if this is a pending download
            if let Some((download_uuid, download_filename)) = pending_download {
                if download_uuid == &uuid && download_filename == &filename {
                    // This is a download request - trigger browser download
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
                    
                    // Clear pending download
                    app_dispatch(AppAction::ClearPendingDownload);
                    return;
                }
            }
            
            // Otherwise show in file viewer
            app_dispatch(AppAction::ShowFileViewer(filename, data));
        }
        ServerMessage::FileUploaded { uuid, filename } => {
            gloo::console::log!(format!("✅ File uploaded: {} for app {}", &filename, uuid));
            // Request updated file list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::ListFiles { uuid, path: "/".to_string() }
            ));
        }
        ServerMessage::FileDeleted { uuid, filename } => {
            gloo::console::log!(format!("🗑️ File deleted: {} for app {}", &filename, uuid));
            // Request updated file list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::ListFiles { uuid, path: "/".to_string() }
            ));
        }
        ServerMessage::DirCreated { uuid, path } => {
            gloo::console::log!(format!("📁 Directory created: {} for app {}", &path, uuid));
            // Request updated file list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::ListFiles { uuid, path: "/".to_string() }
            ));
        }
        ServerMessage::DirDeleted { uuid, path } => {
            gloo::console::log!(format!("🗑️ Directory deleted: {} for app {}", &path, uuid));
            // Request updated file list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                unic0rn_data::ClientMessage::ListFiles { uuid, path: "/".to_string() }
            ));
        }
        ServerMessage::TTYAttached { uuid } => {
            gloo::console::log!(format!("🔌 TTYAttached received for {}", uuid));
            // TTY attached to app
            terminal_dispatch(TerminalAction::CreateTerminal(uuid));
        }
        ServerMessage::TTYDetached { uuid } => {
            // TTY detached
            terminal_dispatch(TerminalAction::DetachTerminal(uuid));
        }
        ServerMessage::TTYOutput { uuid, data } => {
            gloo::console::log!(format!("📥 TTYOutput received for {}: {} bytes", uuid, data.len()));
            
            // Get any buffered incomplete sequence from previous chunk
            let mut buffer = INT10H_BUFFER.lock().unwrap();
            let buffered = buffer.get(&uuid).cloned().unwrap_or_default();
            
            // Combine buffered data with new data
            let output = String::from_utf8_lossy(&data);
            let combined = buffered + &output;
            
            let (terminal_output, canvas_commands, incomplete) = parse_int10h_sequences_with_buffer(&combined, &uuid);
            
            // Store any incomplete sequence for next chunk
            if !incomplete.is_empty() {
                buffer.insert(uuid, incomplete);
            } else {
                buffer.remove(&uuid);
            }
            drop(buffer); // Release lock
            
            // Process any canvas commands
            for cmd in canvas_commands {
                handle_canvas_command(&cmd, uuid);
            }
            
            // Send remaining output to terminal
            if !terminal_output.is_empty() {
                gloo::console::log!(format!("📤 Dispatching {} bytes to terminal", terminal_output.len()));
                terminal_dispatch(TerminalAction::AppendOutput(uuid, terminal_output.into_bytes()));
            } else {
                gloo::console::log!("⚠️ No terminal output after INT10H parsing!");
            }
        }
        ServerMessage::RunGroupList { groups } => {
            gloo::console::log!("RunGroups updated:", groups.len());
            rungroup_dispatch(RunGroupAction::SetGroups(groups));
        }
        ServerMessage::AppKilledForGroup { killed_uuid, group, .. } => {
            gloo::console::log!("App", killed_uuid.to_string(), "killed for group", group);
            app_dispatch(AppAction::RemoveApp(killed_uuid));
        }
        ServerMessage::Error { message, .. } => {
            gloo::console::error!("Server error:", &message);
            app_dispatch(AppAction::SetError(message));
        }
        _ => {
            gloo::console::warn!("⚠️ Unhandled server message type");
        }
    }
}

#[derive(Debug)]
enum CanvasCommand {
    EnterGraphicsMode,  // \x1b[FF
    ExitGraphicsMode,   // \x1b[00
    ShowCanvas,         // \x1b[?10h
    HideCanvas,         // \x1b[?10l
    SetMode320x240,     // \x1b[?10;4h - 320x240 scaled 2x
    Clear,              // \x1b[10;CLR
    Blit { x: u32, y: u32, width: u32, height: u32, data: Vec<u8> },
}

fn parse_int10h_sequences_with_buffer(input: &str, _uuid: &Uuid) -> (String, Vec<CanvasCommand>, String) {
    let mut terminal_output = String::new();
    let mut canvas_commands = Vec::new();
    let mut chars = input.chars().peekable();
    let mut incomplete = String::new();
    
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            // Look for escape sequence
            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['
                
                // Check for mode switching sequences first
                if chars.peek() == Some(&'F') {
                    chars.next(); // consume 'F'
                    if chars.peek() == Some(&'F') {
                        chars.next(); // consume 'F'
                        // Enter graphics mode
                        canvas_commands.push(CanvasCommand::EnterGraphicsMode);
                        set_int10h_mode(*_uuid, true);
                        continue;
                    }
                } else if chars.peek() == Some(&'0') {
                    chars.next(); // consume '0'
                    if chars.peek() == Some(&'0') {
                        chars.next(); // consume '0'
                        // Exit graphics mode
                        canvas_commands.push(CanvasCommand::ExitGraphicsMode);
                        set_int10h_mode(*_uuid, false);
                        continue;
                    } else {
                        // Put back the '0' for other parsing
                        terminal_output.push('\x1b');
                        terminal_output.push('[');
                        terminal_output.push('0');
                    }
                } else if chars.peek() == Some(&'?') {
                    chars.next(); // consume '?'
                    if let Some('1') = chars.next() {
                        if let Some('0') = chars.next() {
                            // Check for mode setting \x1b[?10;4h
                            if chars.peek() == Some(&';') {
                                chars.next(); // consume ';'
                                if chars.peek() == Some(&'4') {
                                    chars.next(); // consume '4'
                                    if chars.peek() == Some(&'h') {
                                        chars.next(); // consume 'h'
                                        canvas_commands.push(CanvasCommand::SetMode320x240);
                                        continue;
                                    }
                                }
                            } else if let Some(cmd) = chars.next() {
                                if cmd == 'h' {
                                    canvas_commands.push(CanvasCommand::ShowCanvas);
                                    continue;
                                } else if cmd == 'l' {
                                    canvas_commands.push(CanvasCommand::HideCanvas);
                                    continue;
                                }
                            }
                        }
                    }
                } else if chars.peek() == Some(&'1') {
                    chars.next(); // consume '1'
                    if chars.peek() == Some(&'0') {
                        chars.next(); // consume '0'
                        if chars.peek() == Some(&';') {
                            chars.next(); // consume ';'
                            
                            // Parse INT10H command
                            let mut cmd_str = String::new();
                            // For BLIT commands, we need to read until we hit a control character
                            // Base64 can contain +/= which are ASCII graphic
                            while let Some(ch) = chars.peek() {
                                // Stop at control characters (< 0x20) or DEL (0x7F)
                                // but allow all printable ASCII including base64 chars
                                if (*ch as u32) < 0x20 || (*ch as u32) == 0x7F {
                                    break;
                                }
                                cmd_str.push(chars.next().unwrap());
                            }
                            
                            if cmd_str == "CLR" {
                                canvas_commands.push(CanvasCommand::Clear);
                                continue;
                            } else if cmd_str.starts_with("BLIT;") {
                                // Parse BLIT command: BLIT;x;y;w;h;base64data
                                let parts: Vec<&str> = cmd_str.split(';').collect();
                                
                                if parts.len() >= 5 {
                                    // Check if we have complete coordinates
                                    if let (Ok(x), Ok(y), Ok(w), Ok(h)) = (
                                        parts[1].parse::<u32>(),
                                        parts[2].parse::<u32>(),
                                        parts[3].parse::<u32>(),
                                        parts[4].parse::<u32>(),
                                    ) {
                                        // Check if we have base64 data
                                        if parts.len() >= 6 {
                                            let base64_data = parts[5];
                                            let expected_base64_len = ((w * h * 3 + 2) / 3) * 4; // Calculate expected base64 length
                                            
                                            // Check if we might have incomplete base64
                                            if base64_data.len() < expected_base64_len as usize {
                                                // Incomplete - buffer the entire escape sequence
                                                incomplete = format!("\x1b[10;{}", cmd_str);
                                                // Don't add to terminal output
                                                continue;
                                            }
                                            
                                            // Try to decode
                                            match base64::engine::general_purpose::STANDARD.decode(base64_data) {
                                                Ok(data) => {
                                                    canvas_commands.push(CanvasCommand::Blit {
                                                        x, y, width: w, height: h, data
                                                    });
                                                    continue;
                                                }
                                                Err(_) => {
                                                    // Might be incomplete, buffer it
                                                    incomplete = format!("\x1b[10;{}", cmd_str);
                                                    continue;
                                                }
                                            }
                                        } else {
                                            // No base64 data yet, buffer
                                            incomplete = format!("\x1b[10;{}", cmd_str);
                                            continue;
                                        }
                                    }
                                } else {
                                    // Not enough parts yet, buffer
                                    incomplete = format!("\x1b[10;{}", cmd_str);
                                    continue;
                                }
                            }
                        }
                    }
                }
                
                // Not an INT10H sequence - pass through to terminal
                terminal_output.push('\x1b');
                terminal_output.push('[');
            } else {
                // Not an escape sequence - pass through
                terminal_output.push('\x1b');
            }
        } else {
            // Regular character - always pass through
            terminal_output.push(ch);
        }
    }
    
    // If we're at the end and have an incomplete escape sequence starting, buffer it
    if terminal_output.ends_with("\x1b") || terminal_output.ends_with("\x1b[") {
        incomplete = terminal_output.chars().rev().take_while(|&c| c == '[' || c == '\x1b').collect::<String>();
        incomplete = incomplete.chars().rev().collect();
        terminal_output.truncate(terminal_output.len() - incomplete.len());
    }
    
    (terminal_output, canvas_commands, incomplete)
}

// Wrapper for backward compatibility
fn parse_int10h_sequences(input: &str, uuid: &Uuid) -> (String, Vec<CanvasCommand>) {
    let (output, commands, _incomplete) = parse_int10h_sequences_with_buffer(input, uuid);
    (output, commands)
}

fn hide_app_canvas(uuid: Uuid) {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let container_id = format!("int10h-container-{}", uuid);
    
    if let Some(container) = document.get_element_by_id(&container_id) {
        let _ = container.set_attribute("style", "display: none;");
    }
}

fn handle_canvas_command(cmd: &CanvasCommand, uuid: Uuid) {
    
    // Get canvas element with app-specific ID
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let container_id = format!("int10h-container-{}", uuid);
    let canvas_id = format!("int10h-canvas-{}", uuid);
    
    match cmd {
        CanvasCommand::EnterGraphicsMode => {
            // Graphics mode already set by parser
        }
        CanvasCommand::ExitGraphicsMode => {
            // Graphics mode already cleared by parser
            // Hide canvas when exiting graphics mode
            hide_app_canvas(uuid);
        }
        CanvasCommand::ShowCanvas => {
            if let Some(container) = document.get_element_by_id(&container_id) {
                let _ = container.set_attribute("style", "display: block;");
            }
        }
        CanvasCommand::HideCanvas => {
            if let Some(container) = document.get_element_by_id(&container_id) {
                let _ = container.set_attribute("style", "display: none;");
            }
        }
        CanvasCommand::SetMode320x240 => {
            // Set canvas to scale 2x for 320x240 mode
            if let Some(canvas) = document.get_element_by_id(&canvas_id) {
                // Store scaling mode for BLIT operations
                let window = web_sys::window().unwrap();
                let _ = js_sys::Reflect::set(
                    &window, 
                    &format!("int10h_scale_{}", uuid).into(),
                    &JsValue::from(2)
                );
                
                // Set pixelated rendering via attribute
                let _ = canvas.set_attribute("style", "image-rendering: pixelated; image-rendering: -moz-crisp-edges; image-rendering: crisp-edges;");
            }
        }
        CanvasCommand::Clear => {
            if let Some(canvas) = document.get_element_by_id(&canvas_id) {
                if let Ok(canvas) = canvas.dyn_into::<HtmlCanvasElement>() {
                    if let Ok(Some(ctx)) = canvas.get_context("2d") {
                        if let Ok(ctx) = ctx.dyn_into::<CanvasRenderingContext2d>() {
                            ctx.set_fill_style_str("#0A0A0A");
                            ctx.fill_rect(0.0, 0.0, 640.0, 480.0);
                        }
                    }
                }
            }
        }
        CanvasCommand::Blit { x, y, width, height, data } => {
            
            if let Some(canvas) = document.get_element_by_id(&canvas_id) {
                if let Ok(canvas) = canvas.dyn_into::<HtmlCanvasElement>() {
                    if let Ok(Some(ctx)) = canvas.get_context("2d") {
                        if let Ok(ctx) = ctx.dyn_into::<CanvasRenderingContext2d>() {
                            // Check if we're in 2x scaling mode
                            let window = web_sys::window().unwrap();
                            let scale = if let Ok(scale_val) = js_sys::Reflect::get(
                                &window,
                                &format!("int10h_scale_{}", uuid).into()
                            ) {
                                scale_val.as_f64().unwrap_or(1.0) as u32
                            } else {
                                1
                            };
                            
                            // Convert RGB888 to RGBA for canvas
                            let mut rgba_data = Vec::with_capacity((width * height * 4) as usize);
                            for chunk in data.chunks(3) {
                                if chunk.len() == 3 {
                                    rgba_data.push(chunk[0]); // R
                                    rgba_data.push(chunk[1]); // G
                                    rgba_data.push(chunk[2]); // B
                                    rgba_data.push(255);      // A
                                }
                            }
                            
                            // Create ImageData at original size
                            let clamped = wasm_bindgen::Clamped(&rgba_data[..]);
                            if let Ok(image_data) = ImageData::new_with_u8_clamped_array_and_sh(
                                clamped,
                                *width,
                                *height,
                            ) {
                                if scale == 2 {
                                    // Draw scaled 2x using drawImage
                                    // First put image data to a temp canvas
                                    let temp_canvas = document.create_element("canvas").unwrap()
                                        .dyn_into::<HtmlCanvasElement>().unwrap();
                                    temp_canvas.set_width(*width);
                                    temp_canvas.set_height(*height);
                                    
                                    if let Ok(Some(temp_ctx)) = temp_canvas.get_context("2d") {
                                        if let Ok(temp_ctx) = temp_ctx.dyn_into::<CanvasRenderingContext2d>() {
                                            let _ = temp_ctx.put_image_data(&image_data, 0.0, 0.0);
                                            
                                            // Now draw scaled to main canvas
                                            ctx.set_image_smoothing_enabled(false);
                                            let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                                                &temp_canvas,
                                                (*x * scale) as f64,
                                                (*y * scale) as f64,
                                                (*width * scale) as f64,
                                                (*height * scale) as f64
                                            );
                                        }
                                    }
                                } else {
                                    // Draw normally at 1:1
                                    let _ = ctx.put_image_data(&image_data, *x as f64, *y as f64);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}