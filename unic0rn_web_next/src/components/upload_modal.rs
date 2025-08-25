use yew::prelude::*;
use web_sys::{DragEvent, FileReader};
use wasm_bindgen::{JsCast, closure::Closure};
use crate::contexts::{use_websocket, use_app_context, use_rungroup_context};
use unic0rn_data::ClientMessage;

#[derive(Properties, PartialEq)]
pub struct UploadModalProps {
    pub show: bool,
    pub on_close: Callback<()>,
    pub updating_app: Option<uuid::Uuid>,
}

#[function_component(UploadModal)]
pub fn upload_modal(props: &UploadModalProps) -> Html {
    let ws_ctx = use_websocket();
    let app_ctx = use_app_context();
    let rungroup_ctx = use_rungroup_context();
    let is_dragging = use_state(|| false);
    let is_uploading = use_state(|| false);
    let auto_restart = use_state(|| false);
    
    if !props.show {
        return html! {};
    }
    
    let on_backdrop_click = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };
    
    let on_drag_over = {
        let is_dragging = is_dragging.clone();
        Callback::from(move |e: DragEvent| {
            e.prevent_default();
            is_dragging.set(true);
        })
    };
    
    let on_drag_leave = {
        let is_dragging = is_dragging.clone();
        Callback::from(move |_: DragEvent| {
            is_dragging.set(false);
        })
    };
    
    let on_drop = {
        let is_dragging = is_dragging.clone();
        let is_uploading = is_uploading.clone();
        let ws_ctx = ws_ctx.clone();
        let app_ctx = app_ctx.clone();
        let rungroup_ctx = rungroup_ctx.clone();
        let on_close = props.on_close.clone();
        let updating_app = props.updating_app;
        let auto_restart_enabled = *auto_restart;
        
        Callback::from(move |e: DragEvent| {
            e.prevent_default();
            is_dragging.set(false);
            
            if let Some(dt) = e.data_transfer() {
                if let Some(files) = dt.files() {
                    if let Some(file) = files.get(0) {
                        let file_name = file.name();
                        
                        // Validate file type
                        if !file_name.ends_with(".wasm") && !file_name.ends_with(".py") {
                            app_ctx.dispatch(crate::contexts::AppAction::SetError(
                                format!("Unsupported file type: {}. Please upload .wasm or .py files.", file_name)
                            ));
                            return;
                        }
                        
                        is_uploading.set(true);
                        let reader = FileReader::new().unwrap();
                        
                        let ws_ctx = ws_ctx.clone();
                        let on_close = on_close.clone();
                        let is_uploading = is_uploading.clone();
                        let app_ctx = app_ctx.clone();
                        let rungroup_ctx = rungroup_ctx.clone();
                        
                        let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                            let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                            if let Ok(result) = reader.result() {
                                if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                                    let array = js_sys::Uint8Array::new(&array_buffer);
                                    let bytes = array.to_vec();
                                    
                                    // Send upload message based on file type
                                    if let Some(uuid) = updating_app {
                                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                            ClientMessage::UpdateApp { uuid, wasm: bytes }
                                        ));
                                    } else if file_name.ends_with(".py") {
                                        // Get current active RunGroup
                                        let active_group = if let Some(selected) = &rungroup_ctx.selected_group {
                                            Some(selected.clone())
                                        } else if let Some(app_uuid) = app_ctx.selected_app {
                                            app_ctx.apps.iter()
                                                .find(|a| a.metadata.uuid == app_uuid)
                                                .map(|a| a.metadata.run_group.clone())
                                        } else {
                                            None
                                        };
                                        
                                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                            ClientMessage::AddPythonApp { 
                                                script_name: file_name.clone(),
                                                script_content: bytes,
                                                run_group: active_group
                                            }
                                        ));
                                    } else {
                                        // For WASM, we need to create metadata
                                        // The server will handle extracting metadata from the WASM
                                        // For now, send with minimal metadata
                                        let meta = unic0rn_data::AppMetadata {
                                            uuid: uuid::Uuid::new_v4(),
                                            about: unic0rn_data::AppAbout {
                                                name: file_name.replace(".wasm", ""),
                                                version: "1.0.0".to_string(),
                                                author: "User".to_string(),
                                                description: "Uploaded WASM app".to_string(),
                                                contact: String::new(),
                                            },
                                            created_at: chrono::Utc::now(),
                                            updated_at: chrono::Utc::now(),
                                            runtime: unic0rn_data::RuntimeConfig {
                                                memory_limit: "100MB".to_string(),
                                                timeout_seconds: 300,
                                                capabilities: vec![],
                                                auto_restart: false,
                                            },
                                            runtime_type: unic0rn_data::RuntimeType::WasmComponent,
                                            runtime_selection: unic0rn_data::RuntimeSelection::Auto,  // Auto-detect runtime
                                            script_name: None,
                                            run_group: {
                                                // Get current active RunGroup
                                                if let Some(selected) = &rungroup_ctx.selected_group {
                                                    selected.clone()
                                                } else if let Some(app_uuid) = app_ctx.selected_app {
                                                    app_ctx.apps.iter()
                                                        .find(|a| a.metadata.uuid == app_uuid)
                                                        .map(|a| a.metadata.run_group.clone())
                                                        .unwrap_or_else(|| "~SYS".to_string())
                                                } else {
                                                    "~SYS".to_string()
                                                }
                                            },
                                            options: unic0rn_data::AppOptions {
                                                auto_restart: auto_restart_enabled,
                                                ..Default::default()
                                            },
                                        };
                                        
                                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                            ClientMessage::AddApp { meta, wasm: bytes }
                                        ));
                                    }
                                    
                                    is_uploading.set(false);
                                    on_close.emit(());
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
    };
    
    let on_file_select = {
        let is_uploading = is_uploading.clone();
        let ws_ctx = ws_ctx.clone();
        let app_ctx = app_ctx.clone();
        let rungroup_ctx = rungroup_ctx.clone();
        let on_close = props.on_close.clone();
        let updating_app = props.updating_app;
        let auto_restart_enabled = *auto_restart;
        
        Callback::from(move |e: Event| {
            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
            if let Some(files) = input.files() {
                if let Some(file) = files.get(0) {
                    let file_name = file.name();
                    
                    // Validate file type  
                    if !file_name.ends_with(".wasm") && !file_name.ends_with(".py") {
                        app_ctx.dispatch(crate::contexts::AppAction::SetError(
                            format!("Unsupported file type: {}. Please upload .wasm or .py files.", file_name)
                        ));
                        return;
                    }
                    
                    is_uploading.set(true);
                    let reader = FileReader::new().unwrap();
                    
                    let ws_ctx = ws_ctx.clone();
                    let on_close = on_close.clone();
                    let is_uploading = is_uploading.clone();
                    let app_ctx = app_ctx.clone();
                    let rungroup_ctx = rungroup_ctx.clone();
                    let file_name = file_name.clone();
                    
                    let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                        let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                        if let Ok(result) = reader.result() {
                            if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                                let array = js_sys::Uint8Array::new(&array_buffer);
                                let bytes = array.to_vec();
                                
                                // Send upload message based on file type (same as drag-drop)
                                if let Some(uuid) = updating_app {
                                    ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                        ClientMessage::UpdateApp { uuid, wasm: bytes }
                                    ));
                                } else if file_name.ends_with(".py") {
                                    // Get current active RunGroup
                                    let active_group = if let Some(selected) = &rungroup_ctx.selected_group {
                                        Some(selected.clone())
                                    } else if let Some(app_uuid) = app_ctx.selected_app {
                                        app_ctx.apps.iter()
                                            .find(|a| a.metadata.uuid == app_uuid)
                                            .map(|a| a.metadata.run_group.clone())
                                    } else {
                                        None
                                    };
                                    
                                    ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                        ClientMessage::AddPythonApp { 
                                            script_name: file_name.clone(),
                                            script_content: bytes,
                                            run_group: active_group
                                        }
                                    ));
                                } else {
                                    // For WASM, need full metadata
                                    let meta = unic0rn_data::AppMetadata {
                                        uuid: uuid::Uuid::new_v4(),
                                        about: unic0rn_data::AppAbout {
                                            name: file_name.replace(".wasm", ""),
                                            version: "1.0.0".to_string(),
                                            author: "User".to_string(),
                                            description: "Uploaded WASM app".to_string(),
                                            contact: String::new(),
                                        },
                                        created_at: chrono::Utc::now(),
                                        updated_at: chrono::Utc::now(),
                                        runtime: unic0rn_data::RuntimeConfig {
                                            memory_limit: "100MB".to_string(),
                                            timeout_seconds: 300,
                                            capabilities: vec![],
                                            auto_restart: false,
                                        },
                                        runtime_type: unic0rn_data::RuntimeType::WasmComponent,
                                        runtime_selection: unic0rn_data::RuntimeSelection::Auto,  // Auto-detect runtime
                                        script_name: None,
                                        run_group: {
                                            if let Some(selected) = &rungroup_ctx.selected_group {
                                                selected.clone()
                                            } else if let Some(app_uuid) = app_ctx.selected_app {
                                                app_ctx.apps.iter()
                                                    .find(|a| a.metadata.uuid == app_uuid)
                                                    .map(|a| a.metadata.run_group.clone())
                                                    .unwrap_or_else(|| "~SYS".to_string())
                                            } else {
                                                "~SYS".to_string()
                                            }
                                        },
                                        options: unic0rn_data::AppOptions {
                                            auto_restart: auto_restart_enabled,
                                            ..Default::default()
                                        },
                                    };
                                    
                                    ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                        ClientMessage::AddApp { 
                                            meta,
                                            wasm: bytes
                                        }
                                    ));
                                }
                                
                                is_uploading.set(false);
                                on_close.emit(());
                            }
                        }
                    }) as Box<dyn FnMut(_)>);
                    
                    reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                    onload.forget();
                    reader.read_as_array_buffer(&file).unwrap();
                }
            }
        })
    };
    
    html! {
        <div 
            class="modal-overlay"
            onclick={on_backdrop_click}
        >
            <div 
                class="modal-content cyber-panel"
                onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
            >
                <div class="upload-modal-header">
                    <h2 class="upload-modal-title">
                        {if props.updating_app.is_some() {
                            "[UPDATE APP]"
                        } else {
                            "[UPLOAD NEW APP]"
                        }}
                    </h2>
                    <button 
                        class="cyber-btn danger upload-modal-close-btn"
                        onclick={Callback::from({
                            let on_close = props.on_close.clone();
                            move |_: MouseEvent| on_close.emit(())
                        })}
                    >
                        {"[×]"}
                    </button>
                </div>
                
                {if *is_uploading {
                    html! {
                        <div class="upload-modal-loading">
                            <div class="upload-modal-spinner"></div>
                            <p class="upload-modal-loading-text">{"UPLOADING..."}</p>
                            <p class="upload-modal-loading-subtext">{"Processing your app"}</p>
                        </div>
                    }
                } else {
                    html! {
                        <div 
                            class={classes!(
                                "upload-zone",
                                (*is_dragging).then_some("drag-over")
                            )}
                            ondragover={on_drag_over}
                            ondragleave={on_drag_leave}
                            ondrop={on_drop}
                        >
                            <div class="upload-modal-dropzone-content">
                                <div class="upload-modal-dropzone-icon">
                                    {"📦"}
                                </div>
                                <div class="upload-modal-dropzone-text">
                                    {"DROP WASM/PYTHON FILES HERE"}
                                </div>
                                <div class="upload-modal-dropzone-subtext">
                                    {"Accepted: .wasm, .py"}
                                </div>
                            </div>
                        </div>
                    }
                }}
                
                <div class="upload-modal-options" style="padding: 1rem; border-top: 1px solid var(--grid-lines);">
                    <label class="upload-modal-checkbox" style="display: flex; align-items: center; gap: 0.5rem; cursor: pointer; color: var(--cyber-cyan);">
                        <input 
                            type="checkbox" 
                            checked={*auto_restart}
                            onchange={Callback::from({
                                let auto_restart = auto_restart.clone();
                                move |e: Event| {
                                    let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                    auto_restart.set(input.checked());
                                }
                            })}
                            style="width: 1.2rem; height: 1.2rem;"
                        />
                        <span style="text-transform: uppercase; font-weight: 600;">
                            {"[AUTO-RESTART] - App will restart automatically after exit"}
                        </span>
                    </label>
                </div>
                
                <div class="upload-modal-footer">
                    <label class="cyber-btn primary upload-modal-file-label">
                        {"[BROWSE FILES]"}
                        <input 
                            type="file" 
                            accept=".wasm,.py"
                            class="upload-modal-file-input"
                            onchange={on_file_select}
                        />
                    </label>
                </div>
            </div>
        </div>
    }
}