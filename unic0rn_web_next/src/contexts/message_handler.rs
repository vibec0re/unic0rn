use crate::types::{ServerMessage, ClientMessage};
use crate::contexts::{AppAction, TerminalAction, RunGroupAction, ws_context::WebSocketAction};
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
            app_dispatch(AppAction::UpdateAppStatus(uuid, crate::types::AppStatus::Running { 
                pid,
                started_at: chrono::Utc::now(),
            }));
            // Request fresh app list to ensure we have latest state
            // This is a temporary workaround - ideally server would send full AppInfo
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(crate::types::ClientMessage::ListApps));
        }
        ServerMessage::AppStopped { uuid, reason } => {
            gloo::console::log!("App stopped:", uuid.to_string());
            // Update app status based on stop reason
            let status = match reason {
                crate::types::StopReason::UserRequested => crate::types::AppStatus::Stopped,
                crate::types::StopReason::Crashed(error) => crate::types::AppStatus::Crashed { 
                    error,
                    crashed_at: chrono::Utc::now(),
                },
                _ => crate::types::AppStatus::Stopped,
            };
            app_dispatch(AppAction::UpdateAppStatus(uuid, status));
            // Request fresh app list to ensure we have latest state
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(crate::types::ClientMessage::ListApps));
        }
        ServerMessage::StdioOutput { uuid, data, .. } => {
            gloo::console::log!(format!("📤 StdioOutput for {} ({} bytes)", uuid, data.len()));
            // IGNORE StdioOutput when TTY is attached - TTY handles all output
            if !attached_ttys.contains(&uuid) {
                gloo::console::log!("  Processing as non-TTY output");
                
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
            gloo::console::log!("App added:", uuid.to_string());
            // Will trigger refresh
        }
        ServerMessage::AppUpdated { uuid } => {
            gloo::console::log!("App updated:", uuid.to_string());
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
                crate::types::ClientMessage::ListFiles { uuid, path: "/".to_string() }
            ));
        }
        ServerMessage::FileDeleted { uuid, filename } => {
            gloo::console::log!(format!("🗑️ File deleted: {} for app {}", &filename, uuid));
            // Request updated file list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                crate::types::ClientMessage::ListFiles { uuid, path: "/".to_string() }
            ));
        }
        ServerMessage::DirCreated { uuid, path } => {
            gloo::console::log!(format!("📁 Directory created: {} for app {}", &path, uuid));
            // Request updated file list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                crate::types::ClientMessage::ListFiles { uuid, path: "/".to_string() }
            ));
        }
        ServerMessage::DirDeleted { uuid, path } => {
            gloo::console::log!(format!("🗑️ Directory deleted: {} for app {}", &path, uuid));
            // Request updated file list
            ws_dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                crate::types::ClientMessage::ListFiles { uuid, path: "/".to_string() }
            ));
        }
        ServerMessage::TTYAttached { uuid } => {
            gloo::console::log!(format!("🔌 TTY attached to app: {}", uuid));
            terminal_dispatch(TerminalAction::CreateTerminal(uuid));
        }
        ServerMessage::TTYDetached { uuid } => {
            gloo::console::log!("TTY detached:", uuid.to_string());
            terminal_dispatch(TerminalAction::DetachTerminal(uuid));
        }
        ServerMessage::TTYOutput { uuid, data } => {
            gloo::console::log!(format!("🔌 TTY output message for {} ({} bytes)", uuid, data.len()));
            
            // Get any buffered incomplete sequence from previous chunk
            let mut buffer = INT10H_BUFFER.lock().unwrap();
            let buffered = buffer.get(&uuid).cloned().unwrap_or_default();
            
            // Combine buffered data with new data
            let output = String::from_utf8_lossy(&data);
            let combined = buffered + &output;
            
            // Debug: log if we see escape sequences
            if combined.contains("\x1b[") {
                gloo::console::log!(format!("🎨 TTY contains escape sequences (first 200 chars): {:?}", 
                    &combined.chars().take(200).collect::<String>()));
            }
            
            let (terminal_output, canvas_commands, incomplete) = parse_int10h_sequences_with_buffer(&combined, &uuid);
            
            // Store any incomplete sequence for next chunk
            if !incomplete.is_empty() {
                gloo::console::log!(format!("📦 Buffering incomplete sequence ({} chars) for next chunk", incomplete.len()));
                buffer.insert(uuid, incomplete);
            } else {
                buffer.remove(&uuid);
            }
            drop(buffer); // Release lock
            
            // Debug: log canvas commands
            if !canvas_commands.is_empty() {
                gloo::console::log!(format!("🎨 Found {} canvas commands!", canvas_commands.len()));
            }
            
            // Process any canvas commands
            for cmd in canvas_commands {
                handle_canvas_command(&cmd, uuid);
            }
            
            // Send remaining output to terminal
            if !terminal_output.is_empty() {
                terminal_dispatch(TerminalAction::AppendOutput(uuid, terminal_output.into_bytes()));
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
            gloo::console::log!("Unhandled message type");
        }
    }
}

#[derive(Debug)]
enum CanvasCommand {
    EnterGraphicsMode,  // \x1b[FF
    ExitGraphicsMode,   // \x1b[00
    ShowCanvas,         // \x1b[?10h
    HideCanvas,         // \x1b[?10l
    Clear,              // \x1b[10;CLR
    Blit { x: u32, y: u32, width: u32, height: u32, data: Vec<u8> },
}

fn parse_int10h_sequences_with_buffer(input: &str, uuid: &Uuid) -> (String, Vec<CanvasCommand>, String) {
    let mut terminal_output = String::new();
    let mut canvas_commands = Vec::new();
    let mut chars = input.chars().peekable();
    let mut incomplete = String::new();
    
    // Debug log the input
    if input.contains("\x1b[") {
        gloo::console::log!(format!("🔍 INT10H Parser input ({} bytes)", input.len()));
    }
    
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
                        set_int10h_mode(*uuid, true);
                        gloo::console::log!("🎨 ENTERING INT10H GRAPHICS MODE");
                        continue;
                    }
                } else if chars.peek() == Some(&'0') {
                    chars.next(); // consume '0'
                    if chars.peek() == Some(&'0') {
                        chars.next(); // consume '0'
                        // Exit graphics mode
                        canvas_commands.push(CanvasCommand::ExitGraphicsMode);
                        set_int10h_mode(*uuid, false);
                        gloo::console::log!("📺 EXITING INT10H GRAPHICS MODE");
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
                            if let Some(cmd) = chars.next() {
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
                                gloo::console::log!("🧹 Parsed CLR command");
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
                                            
                                            gloo::console::log!(format!("📦 BLIT base64: {} chars, expected ~{} for {}x{}", 
                                                base64_data.len(), expected_base64_len, w, h));
                                            
                                            // Check if we might have incomplete base64
                                            if base64_data.len() < expected_base64_len as usize {
                                                // Incomplete - buffer the entire escape sequence
                                                gloo::console::log!("⏳ BLIT command appears incomplete, buffering...");
                                                incomplete = format!("\x1b[10;{}", cmd_str);
                                                // Don't add to terminal output
                                                continue;
                                            }
                                            
                                            // Try to decode
                                            match base64::engine::general_purpose::STANDARD.decode(base64_data) {
                                                Ok(data) => {
                                                    gloo::console::log!(format!("✅ Decoded {} bytes (expected {} for {}x{}x3)", 
                                                        data.len(), w * h * 3, w, h));
                                                    canvas_commands.push(CanvasCommand::Blit {
                                                        x, y, width: w, height: h, data
                                                    });
                                                    continue;
                                                }
                                                Err(e) => {
                                                    // Might be incomplete, buffer it
                                                    gloo::console::log!(format!("⚠️ Base64 decode error: {:?}, buffering...", e));
                                                    incomplete = format!("\x1b[10;{}", cmd_str);
                                                    continue;
                                                }
                                            }
                                        } else {
                                            // No base64 data yet, buffer
                                            gloo::console::log!("⏳ BLIT command missing base64 data, buffering...");
                                            incomplete = format!("\x1b[10;{}", cmd_str);
                                            continue;
                                        }
                                    } else {
                                        gloo::console::error!(format!("❌ Failed to parse BLIT coordinates: {:?}", &parts[1..5]));
                                    }
                                } else {
                                    // Not enough parts yet, buffer
                                    gloo::console::log!("⏳ BLIT command incomplete, buffering...");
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
        gloo::console::log!(format!("📦 Buffering incomplete escape at end: {:?}", incomplete));
    }
    
    (terminal_output, canvas_commands, incomplete)
}

// Wrapper for backward compatibility
fn parse_int10h_sequences(input: &str, uuid: &Uuid) -> (String, Vec<CanvasCommand>) {
    let (output, commands, _incomplete) = parse_int10h_sequences_with_buffer(input, uuid);
    (output, commands)
}

fn handle_canvas_command(cmd: &CanvasCommand, uuid: Uuid) {
    gloo::console::log!(format!("🎨 Canvas command for {}: {:?}", uuid, cmd));
    
    // Get canvas element with app-specific ID
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let container_id = format!("int10h-container-{}", uuid);
    let canvas_id = format!("int10h-canvas-{}", uuid);
    
    match cmd {
        CanvasCommand::EnterGraphicsMode => {
            // Graphics mode already set by parser
            gloo::console::log!(format!("🎨 INT10H Graphics Mode ACTIVATED for app {}", uuid));
        }
        CanvasCommand::ExitGraphicsMode => {
            // Graphics mode already cleared by parser
            gloo::console::log!(format!("📺 INT10H Graphics Mode DEACTIVATED for app {}", uuid));
        }
        CanvasCommand::ShowCanvas => {
            if let Some(container) = document.get_element_by_id(&container_id) {
                let _ = container.set_attribute("style", "display: block; position: absolute; right: 20px; top: 20px; z-index: 1000;");
                gloo::console::log!(format!("✅ INT10H Canvas SHOWN for app {}", uuid));
            } else {
                gloo::console::error!(format!("❌ {} not found!", container_id));
            }
        }
        CanvasCommand::HideCanvas => {
            if let Some(container) = document.get_element_by_id(&container_id) {
                let _ = container.set_attribute("style", "display: none;");
                gloo::console::log!(format!("👻 INT10H Canvas HIDDEN for app {}", uuid));
            }
        }
        CanvasCommand::Clear => {
            if let Some(canvas) = document.get_element_by_id(&canvas_id) {
                if let Ok(canvas) = canvas.dyn_into::<HtmlCanvasElement>() {
                    if let Ok(Some(ctx)) = canvas.get_context("2d") {
                        if let Ok(ctx) = ctx.dyn_into::<CanvasRenderingContext2d>() {
                            ctx.set_fill_style(&JsValue::from_str("#0A0A0A"));
                            ctx.fill_rect(0.0, 0.0, 640.0, 480.0);
                            gloo::console::log!(format!("🧹 INT10H Canvas CLEARED for app {}", uuid));
                        }
                    }
                } else {
                    gloo::console::error!(format!("❌ Failed to cast canvas element for app {}!", uuid));
                }
            } else {
                gloo::console::error!(format!("❌ {} element not found!", canvas_id));
            }
        }
        CanvasCommand::Blit { x, y, width, height, data } => {
            gloo::console::log!(format!("🎨 BLIT for app {}: {}x{} at ({},{}), {} bytes", uuid, width, height, x, y, data.len()));
            
            if let Some(canvas) = document.get_element_by_id(&canvas_id) {
                if let Ok(canvas) = canvas.dyn_into::<HtmlCanvasElement>() {
                    if let Ok(Some(ctx)) = canvas.get_context("2d") {
                        if let Ok(ctx) = ctx.dyn_into::<CanvasRenderingContext2d>() {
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
                            
                            // Create ImageData
                            let clamped = wasm_bindgen::Clamped(&rgba_data[..]);
                            if let Ok(image_data) = ImageData::new_with_u8_clamped_array_and_sh(
                                clamped,
                                *width,
                                *height,
                            ) {
                                // Draw to canvas
                                let _ = ctx.put_image_data(&image_data, *x as f64, *y as f64);
                                gloo::console::log!(format!("✅ BLIT complete for app {}!", uuid));
                            } else {
                                gloo::console::error!(format!("❌ Failed to create ImageData for app {}", uuid));
                            }
                        }
                    }
                }
            }
        }
    }
}