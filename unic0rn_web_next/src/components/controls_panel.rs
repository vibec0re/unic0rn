use yew::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::FileReader;
use crate::types::{AppInfo, AppStatus, ClientMessage, RuntimeType};
use crate::contexts::{use_websocket, use_app_context, use_rungroup_context};
use crate::components::FileManager;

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

#[function_component(ControlsPanel)]
pub fn controls_panel(props: &ControlsPanelProps) -> Html {
    let ws_ctx = use_websocket();
    let app_ctx = use_app_context();
    let rungroup_ctx = use_rungroup_context();
    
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
                        
                        // File Manager component
                        <FileManager app_uuid={uuid} />
                        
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