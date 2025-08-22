use crate::types::{ServerMessage, ClientMessage};
use crate::contexts::{AppAction, TerminalAction, RunGroupAction, ws_context::WebSocketAction};
use wasm_bindgen::prelude::*;
use base64::Engine;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}
use wasm_bindgen::JsCast;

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
                // For non-TTY apps, write to xterm.js if it exists
                let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
                let write_script = format!(r#"
                    if (window.terminals && window.terminals['{}']) {{
                        const term = window.terminals['{}'];
                        const bytes = atob('{}');
                        term.write(bytes);
                    }}
                "#, uuid, uuid, encoded);
                
                let _ = eval(&write_script);
                
                // Also append to terminal outputs for display
                let output = String::from_utf8_lossy(&data).to_string();
                app_dispatch(AppAction::AppendOutput(uuid, output));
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
            terminal_dispatch(TerminalAction::AppendOutput(uuid, data));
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