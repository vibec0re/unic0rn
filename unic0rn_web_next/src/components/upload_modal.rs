use yew::prelude::*;
use web_sys::{DragEvent, File, FileReader};
use wasm_bindgen::{JsCast, closure::Closure};
use crate::contexts::{use_websocket, use_app_context, use_rungroup_context};
use crate::types::ClientMessage;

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
                                        let meta = crate::types::AppMetadata {
                                            uuid: uuid::Uuid::new_v4(),
                                            about: crate::types::AppAbout {
                                                name: file_name.replace(".wasm", ""),
                                                version: "1.0.0".to_string(),
                                                author: "User".to_string(),
                                                description: "Uploaded WASM app".to_string(),
                                                contact: String::new(),
                                            },
                                            created_at: chrono::Utc::now(),
                                            updated_at: chrono::Utc::now(),
                                            runtime: crate::types::RuntimeConfig {
                                                memory_limit: "100MB".to_string(),
                                                timeout_seconds: 300,
                                                capabilities: vec![],
                                                auto_restart: false,
                                            },
                                            runtime_type: crate::types::RuntimeType::WasmComponent,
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
                                    let meta = crate::types::AppMetadata {
                                        uuid: uuid::Uuid::new_v4(),
                                        about: crate::types::AppAbout {
                                            name: file_name.replace(".wasm", ""),
                                            version: "1.0.0".to_string(),
                                            author: "User".to_string(),
                                            description: "Uploaded WASM app".to_string(),
                                            contact: String::new(),
                                        },
                                        created_at: chrono::Utc::now(),
                                        updated_at: chrono::Utc::now(),
                                        runtime: crate::types::RuntimeConfig {
                                            memory_limit: "100MB".to_string(),
                                            timeout_seconds: 300,
                                            capabilities: vec![],
                                            auto_restart: false,
                                        },
                                        runtime_type: crate::types::RuntimeType::WasmComponent,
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
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem;">
                    <h2 style="color: var(--cyber-cyan); font-size: 1.5rem; font-weight: 800;">
                        {if props.updating_app.is_some() {
                            "[UPDATE APP]"
                        } else {
                            "[UPLOAD NEW APP]"
                        }}
                    </h2>
                    <button 
                        class="cyber-btn danger"
                        onclick={Callback::from({
                            let on_close = props.on_close.clone();
                            move |_: MouseEvent| on_close.emit(())
                        })}
                        style="padding: 0.25rem 0.5rem;"
                    >
                        {"[×]"}
                    </button>
                </div>
                
                {if *is_uploading {
                    html! {
                        <div style="padding: 3rem; text-align: center;">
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
                            <div style="text-align: center;">
                                <div style="font-size: 3rem; margin-bottom: 1rem;">
                                    {"📦"}
                                </div>
                                <div style="color: var(--cyber-cyan); font-size: 1.2rem; margin-bottom: 0.5rem;">
                                    {"DROP WASM/PYTHON FILES HERE"}
                                </div>
                                <div style="color: var(--text-muted); font-size: 0.875rem;">
                                    {"Accepted: .wasm, .py"}
                                </div>
                            </div>
                        </div>
                    }
                }}
                
                <div style="margin-top: 1rem; padding-top: 1rem; border-top: 1px solid var(--grid-lines); text-align: center;">
                    <label class="cyber-btn primary" style="cursor: pointer;">
                        {"[BROWSE FILES]"}
                        <input 
                            type="file" 
                            accept=".wasm,.py"
                            style="display: none;"
                            onchange={on_file_select}
                        />
                    </label>
                </div>
            </div>
        </div>
    }
}