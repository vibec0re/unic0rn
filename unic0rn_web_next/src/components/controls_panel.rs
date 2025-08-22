use yew::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::FileReader;
use crate::types::{AppInfo, AppStatus, ClientMessage, RuntimeType};
use crate::contexts::{use_websocket, use_app_context, use_rungroup_context};

#[derive(Properties, Clone)]
pub struct ControlsPanelProps {
    pub app: Option<AppInfo>,
}

impl PartialEq for ControlsPanelProps {
    fn eq(&self, other: &Self) -> bool {
        // Only re-render if app actually changes (uuid or status)
        match (&self.app, &other.app) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                a.metadata.uuid == b.metadata.uuid 
                && matches!(&a.status, crate::types::AppStatus::Running { .. }) == matches!(&b.status, crate::types::AppStatus::Running { .. })
            },
            _ => false,
        }
    }
}

fn format_file_size(size: u64) -> String {
    if size < 1024 {
        format!("{} B", size)
    } else if size < 1024 * 1024 {
        format!("{:.1} KB", size as f64 / 1024.0)
    } else {
        format!("{:.1} MB", size as f64 / 1_048_576.0)
    }
}

#[function_component(ControlsPanel)]
pub fn controls_panel(props: &ControlsPanelProps) -> Html {
    let ws_ctx = use_websocket();
    let app_ctx = use_app_context();
    let rungroup_ctx = use_rungroup_context();
    let current_dir = use_state(|| "/".to_string());
    
    html! {
        <div class="cyber-panel" style="width: 250px; display: flex; flex-direction: column; border-left: 1px solid var(--grid-lines);">
            <div style="padding: 0.5rem; border-bottom: 1px solid rgba(255, 0, 127, 0.2); background: linear-gradient(135deg, rgba(255, 0, 127, 0.12), rgba(157, 0, 255, 0.08));">
                <div style="color: var(--cyber-pink); font-weight: 600; text-align: center; padding: 2px; text-shadow: 0 0 3px var(--cyber-pink), 0 0 6px rgba(255, 0, 127, 0.4);">
                    {"⟨ CONTROLS ⟩"}
                </div>
            </div>
            
            {if let Some(app) = &props.app {
                let uuid = app.metadata.uuid;
                let is_running = matches!(app.status, AppStatus::Running{..});
                
                let on_start = {
                    let ws_ctx = ws_ctx.clone();
                    let app_ctx = app_ctx.clone();
                    Callback::from(move |_| {
                        gloo::console::log!("START button clicked for", uuid.to_string());
                        // Clear terminal output before starting
                        app_ctx.dispatch(crate::contexts::AppAction::ClearOutput(uuid));
                        
                        // Start app and subscribe
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            ClientMessage::StartApp { uuid }
                        ));
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            ClientMessage::SubscribeToApp { uuid }
                        ));
                        // Auto-attach TTY after starting like original
                        gloo::console::log!(format!("🔌 Sending AttachTTY for {}", uuid));
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            ClientMessage::AttachTTY { uuid }
                        ));
                    })
                };
                
                let on_stop = {
                    let ws_ctx = ws_ctx.clone();
                    Callback::from(move |_| {
                        gloo::console::log!("STOP button clicked for", uuid.to_string());
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            ClientMessage::StopApp { uuid }
                        ));
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            ClientMessage::UnsubscribeFromApp { uuid }
                        ));
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            ClientMessage::DetachTTY { uuid }
                        ));
                    })
                };
                
                let on_delete = {
                    let ws_ctx = ws_ctx.clone();
                    Callback::from(move |_| {
                        if web_sys::window().unwrap()
                            .confirm_with_message("D3L3T3 TH1S 4PP F0R3V3R?")
                            .unwrap_or(false) 
                        {
                            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                ClientMessage::DeleteApp { uuid }
                            ));
                        }
                    })
                };
                
                html! {
                    <>
                        <div style="padding: 0.5rem;">
                            {if is_running {
                                html! {
                                    <button
                                        onclick={on_stop}
                                        class="cyber-btn danger"
                                        style="width: 100%; margin-bottom: 1rem; margin-top: 0.5rem; text-align: left; padding: 0.5rem 1rem; font-size: 0.875rem;"
                                    >
                                        {"[■] STOP"}
                                    </button>
                                }
                            } else {
                                html! {
                                    <button
                                        onclick={on_start}
                                        class="cyber-btn success"
                                        style="width: 100%; margin-bottom: 1rem; margin-top: 0.5rem; text-align: left; padding: 0.5rem 1rem; font-size: 0.875rem;"
                                    >
                                        {"[▶] RUN"}
                                    </button>
                                }
                            }}
                            
                            // UPDATE button - hidden when running
                            {if !matches!(app.metadata.runtime_type, RuntimeType::PythonScript) && !is_running {
                                html! {
                                    <label
                                        class="cyber-btn"
                                        style="cursor: pointer; width: 100%; margin-bottom: 1rem; text-align: left; display: block; font-size: 0.875rem; padding: 0.5rem 1rem;"
                                    >
                                        {"[⚡] UPDATE"}
                                        <input
                                            type="file"
                                            accept=".wasm"
                                            style="display: none;"
                                            onchange={{
                                                let ws_ctx = ws_ctx.clone();
                                                Callback::from(move |e: Event| {
                                                    if let Ok(input) = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>() {
                                                        if let Some(files) = input.files() {
                                                            if let Some(file) = files.item(0) {
                                                                let reader = FileReader::new().unwrap();
                                                                let ws_ctx = ws_ctx.clone();
                                                                
                                                                let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                                                                    let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                                                                    if let Ok(result) = reader.result() {
                                                                        if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                                                                            let array = js_sys::Uint8Array::new(&array_buffer);
                                                                            let wasm = array.to_vec();
                                                                            
                                                                            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                                                ClientMessage::UpdateApp { uuid, wasm }
                                                                            ));
                                                                        }
                                                                    }
                                                                }) as Box<dyn FnMut(web_sys::Event)>);
                                                                
                                                                reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                                                                reader.read_as_array_buffer(&file).unwrap();
                                                                onload.forget();
                                                            }
                                                        }
                                                    }
                                                })
                                            }}
                                        />
                                    </label>
                                }
                            } else {
                                html! {}
                            }}
                            
                            // DELETE button - hidden when running
                            {if !is_running {
                                html! {
                                    <button
                                        onclick={on_delete}
                                        class="cyber-btn danger"
                                        style="width: 100%; margin-bottom: 1rem; text-align: left; padding: 0.5rem 1rem; font-size: 0.875rem;"
                                    >
                                        {"[🗑] DELETE"}
                                    </button>
                                }
                            } else {
                                html! {}
                            }}
                            
                            // RunGroup dropdown
                            <div style="margin-top: 0.5rem; padding-top: 0.5rem; border-top: 1px solid var(--grid-lines);">
                                <label style="display: block; color: var(--text-muted); font-size: 0.75rem; margin-bottom: 0.25rem;">
                                    {"RUNGROUP:"}
                                </label>
                                <select
                                    class="cyber-btn"
                                    style="width: 100%; padding: 0.25rem; background: var(--terminal-gray); border: 1px solid var(--grid-lines); color: var(--text-primary);"
                                    value={app.metadata.run_group.clone()}
                                    onchange={
                                        let ws_ctx = ws_ctx.clone();
                                        Callback::from(move |e: Event| {
                                            if let Ok(select) = e.target().unwrap().dyn_into::<web_sys::HtmlSelectElement>() {
                                                let group = select.value();
                                                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                    ClientMessage::SetRunGroup { uuid, group }
                                                ));
                                            }
                                        })
                                    }
                                >
                                    {for rungroup_ctx.groups.iter().map(|group| {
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
                        
                        // Files section
                        <div style="border-top: 1px solid var(--grid-lines); margin-top: 0.5rem;">
                            // Path header
                            <div style="padding: 0.25rem 0.5rem; background: var(--void-black); border-bottom: 1px solid var(--grid-lines); font-size: 0.7rem; color: var(--cyber-pink); font-family: monospace;">
                                {format!("[{}]", &*current_dir)}
                            </div>
                            <div style="padding: 0.5rem; display: flex; justify-content: space-between; align-items: center;">
                                <span style="font-weight: 600; color: var(--cyber-cyan);">{"FILES:"}</span>
                                <label class="cyber-btn" style="padding: 0.25rem 0.5rem; font-size: 0.75rem; cursor: pointer;">
                                    {"[+] UPLOAD"}
                                    <input 
                                        type="file" 
                                        style="display: none;"
                                        onchange={{
                                            let ws_ctx = ws_ctx.clone();
                                            Callback::from(move |e: Event| {
                                                if let Ok(input) = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>() {
                                                    if let Some(files) = input.files() {
                                                        if let Some(file) = files.item(0) {
                                                            let filename = file.name();
                                                            gloo::console::log!("Uploading file to app:", &filename);
                                                            
                                                            let reader = FileReader::new().unwrap();
                                                            let ws_ctx = ws_ctx.clone();
                                                            
                                                            let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                                                                let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                                                                if let Ok(result) = reader.result() {
                                                                    if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                                                                        let array = js_sys::Uint8Array::new(&array_buffer);
                                                                        let data = array.to_vec();
                                                                        
                                                                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                                            ClientMessage::UploadFile { 
                                                                                uuid,
                                                                                filename: filename.clone(),
                                                                                data
                                                                            }
                                                                        ));
                                                                    }
                                                                }
                                                            }) as Box<dyn FnMut(web_sys::Event)>);
                                                            
                                                            reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                                                            reader.read_as_array_buffer(&file).unwrap();
                                                            onload.forget();
                                                        }
                                                    }
                                                }
                                            })
                                        }}
                                    />
                                </label>
                            </div>
                            <div style="max-height: 200px; overflow-y: auto;">
                                {if let Some(files) = app_ctx.app_files.get(&uuid) {
                                    if files.is_empty() {
                                        html! {
                                            <div style="padding: 0.5rem; color: var(--text-muted); font-size: 0.875rem;">
                                                {"No files"}
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <div style="padding: 0 0.5rem;">
                                                // Add parent directory navigation if not at root
                                                {if &*current_dir != "/" {
                                                    let current_dir_clone = current_dir.clone();
                                                    html! {
                                                        <div 
                                                            style="padding: 0.25rem 0; border-bottom: 1px solid var(--void-black); cursor: pointer;"
                                                            onclick={Callback::from(move |_| {
                                                                let parent = std::path::Path::new(&*current_dir_clone)
                                                                    .parent()
                                                                    .map(|p| p.to_string_lossy().to_string())
                                                                    .unwrap_or_else(|| "/".to_string());
                                                                current_dir_clone.set(parent);
                                                                // TODO: Request files for parent directory
                                                            })}
                                                        >
                                                            <div style="display: flex; justify-content: space-between; align-items: center; font-size: 0.75rem;">
                                                                <span style="color: var(--cyber-cyan); flex: 1;">
                                                                    {"📁 .."}
                                                                </span>
                                                                <span style="color: var(--text-muted); margin-right: 0.5rem;">
                                                                    {"-"}
                                                                </span>
                                                            </div>
                                                        </div>
                                                    }
                                                } else {
                                                    html! {}
                                                }}
                                                
                                                {for files.iter().map(|file| {
                                                    let size = if file.is_dir { 
                                                        "-".to_string() 
                                                    } else { 
                                                        format_file_size(file.size) 
                                                    };
                                                    let filename = file.name.clone();
                                                    let filepath = file.path.clone();
                                                    let filename_show = filename.clone();
                                                    let filename_dl = filename.clone();
                                                    let filename_del = filename.clone();
                                                    let ws_ctx_show = ws_ctx.clone();
                                                    let ws_ctx_dl = ws_ctx.clone();
                                                    let ws_ctx_del = ws_ctx.clone();
                                                    let is_dir = file.is_dir;
                                                    let current_dir_clone = current_dir.clone();
                                                    
                                                    html! {
                                                        <div style="padding: 0.25rem 0; border-bottom: 1px solid var(--void-black);">
                                                            <div 
                                                                style={format!(
                                                                    "display: flex; justify-content: space-between; align-items: center; font-size: 0.75rem; {}",
                                                                    if is_dir { "cursor: pointer;" } else { "" }
                                                                )}
                                                                onclick={if is_dir {
                                                                    let new_path = filepath.clone();
                                                                    Callback::from(move |_| {
                                                                        current_dir_clone.set(new_path.clone());
                                                                        // TODO: Request files for new directory
                                                                    })
                                                                } else {
                                                                    Callback::from(|_| {})
                                                                }}
                                                            >
                                                                <span style={format!(
                                                                    "color: {}; flex: 1;",
                                                                    if is_dir { "var(--cyber-cyan)" } else { "var(--text-primary)" }
                                                                )}>
                                                                    {if is_dir { "📁 " } else { "📄 " }}{&file.name}
                                                                </span>
                                                                <span style="color: var(--text-muted); margin-right: 0.5rem;">
                                                                    {size}
                                                                </span>
                                                            </div>
                                                            {if !is_dir {
                                                                html! {
                                                                    <div style="display: flex; gap: 0.25rem; margin-top: 0.25rem;">
                                                                        <button
                                                                            onclick={Callback::from(move |_| {
                                                                                // Request file for viewing
                                                                                ws_ctx_show.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                                                    ClientMessage::DownloadFile { uuid, filename: filename_show.clone() }
                                                                                ));
                                                                            })}
                                                                            style="padding: 0.125rem 0.25rem; font-size: 0.65rem; background: var(--void-black); border: 1px solid var(--grid-lines); color: var(--matrix-green); cursor: pointer;"
                                                                            class="hover:border-green-500 hover:text-green-400"
                                                                        >
                                                                            {"SHOW"}
                                                                        </button>
                                                                        <button
                                                                            onclick={{
                                                                                let app_ctx_dl = app_ctx.clone();
                                                                                let ws_ctx_for_dl = ws_ctx_dl.clone();
                                                                                let filename_for_dl = filename_dl.clone();
                                                                                Callback::from(move |_| {
                                                                                    // Mark as pending download so we know to download, not view
                                                                                    app_ctx_dl.dispatch(crate::contexts::AppAction::SetPendingDownload(uuid, filename_for_dl.clone()));
                                                                                    ws_ctx_for_dl.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                                                        ClientMessage::DownloadFile { uuid, filename: filename_for_dl.clone() }
                                                                                    ));
                                                                                })
                                                                            }}
                                                                            style="padding: 0.125rem 0.25rem; font-size: 0.65rem; background: var(--void-black); border: 1px solid var(--grid-lines); color: var(--cyber-cyan); cursor: pointer;"
                                                                            class="hover:border-cyan-500 hover:text-cyan-400"
                                                                        >
                                                                            {"SAVE"}
                                                                        </button>
                                                                        <button
                                                                            onclick={Callback::from(move |_| {
                                                                                if web_sys::window().unwrap().confirm_with_message(&format!("D3L3T3 F1L3 {}?", &filename_del)).unwrap_or(false) {
                                                                                    ws_ctx_del.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                                                        ClientMessage::DeleteFile { uuid, filename: filename_del.clone() }
                                                                                    ));
                                                                                }
                                                                            })}
                                                                            style="padding: 0.125rem 0.25rem; font-size: 0.65rem; background: var(--void-black); border: 1px solid var(--grid-lines); color: var(--error-red); cursor: pointer;"
                                                                            class="hover:border-red-500 hover:text-red-400"
                                                                        >
                                                                            {"D3L"}
                                                                        </button>
                                                                    </div>
                                                                }
                                                            } else {
                                                                html! {}
                                                            }}
                                                        </div>
                                                    }
                                                })}
                                            </div>
                                        }
                                    }
                                } else {
                                    html! {
                                        <div style="padding: 0.5rem; color: var(--text-muted); font-size: 0.875rem;">
                                            {"No files"}
                                        </div>
                                    }
                                }}
                            </div>
                        </div>
                        
                        // Summary section
                        <div style="border-top: 1px solid var(--grid-lines); margin-top: auto; padding: 0.5rem;">
                            <div style="font-weight: 600; color: var(--cyber-pink); margin-bottom: 0.5rem;">
                                {"[APP SUMMARY]"}
                            </div>
                            <div style="font-size: 0.65rem; font-family: monospace; color: var(--text-muted);">
                                <div style="color: var(--matrix-green);">
                                    {format!("STATUS: {}",
                                        match &app.status {
                                            AppStatus::Running { .. } => "RUNNING",
                                            AppStatus::Stopped => "STOPPED",
                                            AppStatus::Crashed { .. } => "CRASHED",
                                            _ => "UNKNOWN"
                                        }
                                    )}
                                </div>
                                {if is_running {
                                    if let Some(metrics) = app_ctx.metrics.get(&uuid) {
                                        let mem_mb = metrics.memory_bytes as f64 / 1_048_576.0;
                                        let cpu_ms = metrics.cpu_time_ms;
                                        let runtime_s = metrics.wall_time_ms / 1000;
                                        let runtime_str = if runtime_s < 60 {
                                            format!("{}s", runtime_s)
                                        } else if runtime_s < 3600 {
                                            format!("{}m {}s", runtime_s / 60, runtime_s % 60)
                                        } else {
                                            format!("{}h {}m", runtime_s / 3600, (runtime_s % 3600) / 60)
                                        };
                                        
                                        html! {
                                            <>
                                                <div style="margin-top: 0.25rem;">
                                                    {format!("MEMORY: {:.1} MB", mem_mb)}
                                                </div>
                                                <div>
                                                    {format!("CPU TIME: {} ms", cpu_ms)}
                                                </div>
                                                <div>
                                                    {format!("RUNTIME: {}", runtime_str)}
                                                </div>
                                            </>
                                        }
                                    } else {
                                        html! {}
                                    }
                                } else {
                                    html! {}
                                }}
                                <div style="margin-top: 0.25rem;">
                                    {{
                                        let files = app_ctx.app_files.get(&uuid);
                                        let file_count = files.map(|f| f.len()).unwrap_or(0);
                                        let total_size = files
                                            .map(|f| f.iter().map(|file| file.size).sum::<u64>())
                                            .unwrap_or(0) as f64 / 1024.0;
                                        format!("FILES: {} ({:.1} KB)", file_count, total_size)
                                    }}
                                </div>
                            </div>
                        </div>
                    </>
                }
            } else {
                html! {
                    <div style="flex: 1; display: flex; align-items: center; justify-content: center; color: var(--text-muted);">
                        {"SELECT AN APP"}
                    </div>
                }
            }}
        </div>
    }
}