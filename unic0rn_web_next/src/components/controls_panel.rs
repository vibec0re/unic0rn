use yew::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::FileReader;
use unic0rn_data::{AppInfo, AppStatus, ClientMessage, RuntimeType};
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
                && matches!(&a.status, unic0rn_data::AppStatus::Running { .. }) == matches!(&b.status, unic0rn_data::AppStatus::Running { .. })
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
        <div class="cyber-panel controls-panel">
            <div class="controls-header">
                <div class="controls-title">
                    {"⟨ CONTROLS ⟩"}
                </div>
            </div>
            
            {if let Some(app) = &props.app {
                let uuid = app.metadata.uuid;
                let is_running = matches!(app.status, AppStatus::Running{..});
                let is_starting = matches!(app.status, AppStatus::Starting);
                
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
                        // Sending AttachTTY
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
                        <div class="controls-content">
                            {if is_running {
                                html! {
                                    <button
                                        onclick={on_stop}
                                        class="cyber-btn danger controls-btn"
                                    >
                                        {"[■] STOP"}
                                    </button>
                                }
                            } else if is_starting {
                                html! {
                                    <button
                                        class="cyber-btn success controls-btn starting"
                                        disabled={true}
                                    >
                                        {"[⟳] STARTING"}
                                    </button>
                                }
                            } else {
                                html! {
                                    <button
                                        onclick={on_start}
                                        class="cyber-btn success controls-btn"
                                    >
                                        {"[▶] RUN"}
                                    </button>
                                }
                            }}
                            
                            // UPDATE button - hidden when running or starting
                            {if !matches!(app.metadata.runtime_type, RuntimeType::PythonScript) && !is_running && !is_starting {
                                html! {
                                    <label
                                        class="cyber-btn controls-upload-label"
                                    >
                                        {"[⚡] UPDATE"}
                                        <input
                                            type="file"
                                            accept=".wasm"
                                            class="controls-upload-input"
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
                            
                            // DELETE button - hidden when running or starting
                            {if !is_running && !is_starting {
                                html! {
                                    <button
                                        onclick={on_delete}
                                        class="cyber-btn danger controls-btn"
                                    >
                                        {"[🗑] DELETE"}
                                    </button>
                                }
                            } else {
                                html! {}
                            }}
                            
                            // RunGroup dropdown
                            <div class="controls-rungroup">
                                <label class="controls-rungroup-label">
                                    {"RUNGROUP:"}
                                </label>
                                <select
                                    class="cyber-btn controls-rungroup-select"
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
                            
                            // Auto-restart checkbox
                            <div class="controls-auto-restart">
                                <label class="controls-checkbox-label">
                                    <input 
                                        type="checkbox"
                                        class="controls-checkbox"
                                        checked={app.metadata.options.auto_restart}
                                        onchange={
                                            let ws_ctx = ws_ctx.clone();
                                            let meta = app.metadata.clone();
                                            Callback::from(move |e: Event| {
                                                if let Ok(input) = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>() {
                                                    let mut updated_meta = meta.clone();
                                                    updated_meta.options.auto_restart = input.checked();
                                                    ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                        ClientMessage::SetMetadata { uuid, meta: updated_meta }
                                                    ));
                                                }
                                            })
                                        }
                                    />
                                    <span class="controls-checkbox-text">
                                        {"AUTO-RESTART"}
                                    </span>
                                </label>
                            </div>
                        </div>
                        
                        // File Manager component
                        <FileManager app_uuid={uuid} />
                        
                        // Summary section
                        <div class="controls-summary">
                            <div class="controls-summary-title">
                                {"[APP SUMMARY]"}
                            </div>
                            <div class="controls-summary-stats">
                                <div class="controls-summary-status">
                                    {format!("STATUS: {}",
                                        match &app.status {
                                            AppStatus::Running { .. } => "RUNNING",
                                            AppStatus::Starting => "STARTING",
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
                                                <div class="controls-summary-metric">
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
                                <div class="controls-metric-row">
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
                    <div class="controls-no-app">
                        {"SELECT AN APP"}
                    </div>
                }
            }}
        </div>
    }
}