use yew::prelude::*;
use crate::contexts::{use_app_context, use_websocket, AppAction};
use unic0rn_data::ClientMessage;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::FileReader;

#[derive(Properties, PartialEq)]
pub struct FileManagerProps {
    pub app_uuid: uuid::Uuid,
}

#[function_component(FileManager)]
pub fn file_manager(props: &FileManagerProps) -> Html {
    let app_ctx = use_app_context();
    let ws_ctx = use_websocket();
    let app_uuid = props.app_uuid;
    
    let current_path = use_state(|| "/".to_string());
    let upload_ref = use_node_ref();
    
    // Get files for this app
    let files = app_ctx.app_files.get(&app_uuid).cloned().unwrap_or_default();
    
    // Navigate to a path
    let navigate_to = {
        let ws_ctx = ws_ctx.clone();
        let current_path = current_path.clone();
        Callback::from(move |path: String| {
            current_path.set(path.clone());
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::ListFiles { 
                    uuid: app_uuid, 
                    path 
                }
            ));
        })
    };
    
    // Navigate up one directory
    let navigate_up = {
        let current = (*current_path).clone();
        let navigate_to = navigate_to.clone();
        Callback::from(move |_| {
            if current != "/" {
                let parts: Vec<&str> = current.split('/').collect();
                let new_path = if parts.len() > 2 {
                    parts[..parts.len() - 1].join("/")
                } else {
                    "/".to_string()
                };
                navigate_to.emit(new_path);
            }
        })
    };
    
    // Upload file
    let on_upload = {
        let upload_ref = upload_ref.clone();
        Callback::from(move |_| {
            if let Some(input) = upload_ref.cast::<web_sys::HtmlInputElement>() {
                input.click();
            }
        })
    };
    
    // Handle file selection
    let on_file_change = {
        let ws_ctx = ws_ctx.clone();
        let current_path = current_path.clone();
        Callback::from(move |e: Event| {
            if let Ok(input) = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>() {
                if let Some(files) = input.files() {
                    if let Some(file) = files.item(0) {
                        let file_name = file.name();
                        let reader = FileReader::new().unwrap();
                        
                        let ws_ctx = ws_ctx.clone();
                        let current_path = current_path.clone();
                        let closure = Closure::wrap(Box::new(move |_: web_sys::Event| {
                            if let Ok(result) = reader.result() {
                                if let Some(array_buffer) = result.dyn_ref::<js_sys::ArrayBuffer>() {
                                    let array = js_sys::Uint8Array::new(array_buffer);
                                    let bytes = array.to_vec();
                                    
                                    ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                        ClientMessage::UploadFile {
                                            uuid: app_uuid,
                                            filename: format!("{}{}", *current_path, file_name),
                                            data: bytes,
                                        }
                                    ));
                                }
                            }
                        }) as Box<dyn FnMut(web_sys::Event)>);
                        
                        let reader_clone = reader.clone();
                        reader_clone.set_onload(Some(closure.as_ref().unchecked_ref()));
                        closure.forget();
                        let _ = reader.read_as_array_buffer(&file);
                    }
                }
            }
        })
    };
    
    // Refresh files
    let on_refresh = {
        let navigate_to = navigate_to.clone();
        let current = (*current_path).clone();
        Callback::from(move |_| {
            navigate_to.emit(current.clone());
        })
    };
    
    // Create directory
    let on_mkdir = {
        let ws_ctx = ws_ctx.clone();
        let current_path = current_path.clone();
        Callback::from(move |_| {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(name)) = window.prompt_with_message("Enter directory name:") {
                    if !name.is_empty() {
                        let path = format!("{}{}", *current_path, name);
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            ClientMessage::CreateDir {
                                uuid: app_uuid,
                                path,
                            }
                        ));
                    }
                }
            }
        })
    };
    
    html! {
        <div class="file-manager-container">
            <div class="file-manager-header">
                <div class="file-manager-header-row">
                    <div class="file-manager-header-title">{"📁 FILES"}</div>
                    <div class="file-manager-actions">
                        <button class="file-manager-btn cyber-btn" onclick={on_upload.clone()}>
                            {"📤 Upload"}
                        </button>
                        <button class="file-manager-btn cyber-btn" onclick={on_refresh}>
                            {"🔄 Refresh"}
                        </button>
                        <button class="file-manager-btn cyber-btn" onclick={on_mkdir}>
                            {"📁 New Dir"}
                        </button>
                    </div>
                </div>
            </div>
            
            <div class="file-manager-path">
                {&*current_path}
            </div>
            
            {if *current_path != "/" {
                html! {
                    <div class="file-entry file-entry-parent" onclick={navigate_up}>
                        <span class="file-entry-parent-label">{"⬆️ .."}</span>
                    </div>
                }
            } else {
                html! {}
            }}
            
            <div class="file-manager-list">
                {if files.is_empty() {
                    html! {
                        <div class="file-manager-empty">
                            {"No files in this directory"}
                        </div>
                    }
                } else {
                    html! {
                        <div class="file-manager-list-content">
                            {for files.iter().map(|file| {
                                let is_dir = file.is_dir;
                                let file_name = file.name.clone();
                                let file_path = file.path.clone();
                                let file_size = file.size;
                                
                                let on_click = if is_dir {
                                    let navigate_to = navigate_to.clone();
                                    Callback::from(move |_| navigate_to.emit(file_path.clone()))
                                } else {
                                    let ws_ctx = ws_ctx.clone();
                                    let filename = file_name.clone();
                                    Callback::from(move |_| {
                                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                            ClientMessage::DownloadFile {
                                                uuid: app_uuid,
                                                filename: filename.clone(),
                                            }
                                        ));
                                    })
                                };
                                
                                let on_delete = {
                                    let ws_ctx = ws_ctx.clone();
                                    if is_dir {
                                        let path = file_path.clone();
                                        Callback::from(move |e: MouseEvent| {
                                            e.stop_propagation();
                                            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                ClientMessage::DeleteDir {
                                                    uuid: app_uuid,
                                                    path: path.clone(),
                                                }
                                            ));
                                        })
                                    } else {
                                        let filename = file_name.clone();
                                        Callback::from(move |e: MouseEvent| {
                                            e.stop_propagation();
                                            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                ClientMessage::DeleteFile {
                                                    uuid: app_uuid,
                                                    filename: filename.clone(),
                                                }
                                            ));
                                        })
                                    }
                                };
                                
                                html! {
                                    <div class="file-entry">
                                        <div class="file-entry-row" onclick={on_click}>
                                            <span class={classes!(
                                                "file-entry-name",
                                                is_dir.then(|| "dir").or(Some("file"))
                                            )}>
                                                {if is_dir { "📁 " } else { "📄 " }}
                                                {&file_name}
                                            </span>
                                            {if !is_dir {
                                                html! {
                                                    <span class="file-entry-size">
                                                        {format_file_size(file_size)}
                                                    </span>
                                                }
                                            } else {
                                                html! {}
                                            }}
                                            <button class="file-entry-action-btn delete" onclick={on_delete}>
                                                {"🗑️"}
                                            </button>
                                        </div>
                                    </div>
                                }
                            })}
                        </div>
                    }
                }}
            </div>
            
            <input
                type="file"
                ref={upload_ref}
                style="display: none;"
                onchange={on_file_change}
            />
        </div>
    }
}

fn format_file_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}