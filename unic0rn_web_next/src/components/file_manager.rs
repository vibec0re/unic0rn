use yew::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::FileReader;
use uuid::Uuid;
use crate::types::{FileInfo, ClientMessage};
use crate::contexts::{use_websocket, use_app_context};

#[derive(Properties, Clone, PartialEq)]
pub struct FileManagerProps {
    pub app_uuid: Uuid,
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

#[function_component(FileManager)]
pub fn file_manager(props: &FileManagerProps) -> Html {
    let ws_ctx = use_websocket();
    let app_ctx = use_app_context();
    let current_dir = use_state(|| "/".to_string());
    let uuid = props.app_uuid;
    
    // Request files when directory changes OR on component mount
    {
        let ws_ctx = ws_ctx.clone();
        let current_dir = current_dir.clone();
        let uuid = uuid.clone();
        use_effect_with(current_dir.clone(), move |dir| {
            let path_to_request = if &**dir == "/" {
                "/".to_string()
            } else {
                (**dir).clone()
            };
            gloo::console::log!(format!("📂 Requesting files for app {} at path: {}", uuid, &path_to_request));
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::ListFiles { 
                    uuid, 
                    path: path_to_request
                }
            ));
            || {}
        });
    }
    
    // Also refresh files periodically (workaround until we have proper server events)
    {
        let ws_ctx = ws_ctx.clone();
        let current_dir = current_dir.clone();
        let uuid = uuid.clone();
        use_effect_with(current_dir.clone(), move |dir| {
            let ws_ctx = ws_ctx.clone();
            let dir_clone = (**dir).clone();
            let interval = gloo::timers::callback::Interval::new(5000, move || {
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    ClientMessage::ListFiles { 
                        uuid, 
                        path: dir_clone.clone() 
                    }
                ));
            });
            
            move || drop(interval)
        });
    }
    
    // Get files for current app and sort directories first
    let mut files = app_ctx.app_files.get(&uuid).cloned().unwrap_or_default();
    files.sort_by(|a, b| {
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.cmp(&b.name)
        }
    });
    
    // Navigate to directory
    let on_navigate_dir = {
        let current_dir = current_dir.clone();
        Callback::from(move |new_path: String| {
            current_dir.set(new_path);
        })
    };
    
    // Navigate to parent
    let on_navigate_parent = {
        let current_dir = current_dir.clone();
        Callback::from(move |_| {
            let parent = std::path::Path::new(&**current_dir)
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "/".to_string());
            current_dir.set(parent);
        })
    };
    
    html! {
        <div style="border-top: 1px solid var(--grid-lines); margin-top: 0.5rem;">
            // Files header with buttons
            <div style="padding: 0.5rem;">
                <div style="display: flex; justify-content: space-between; align-items: center;">
                    <span style="font-weight: 600; color: var(--cyber-cyan);">{"FILES:"}</span>
                    <div style="display: flex; flex-direction: column; gap: 0.25rem;">
                        <button 
                            class="cyber-btn" 
                            style="padding: 0.25rem 0.5rem; font-size: 0.75rem;"
                            onclick={{
                                let ws_ctx = ws_ctx.clone();
                                let current_dir = current_dir.clone();
                                Callback::from(move |_| {
                                    if let Some(window) = web_sys::window() {
                                        if let Ok(Some(name)) = window.prompt_with_message("Enter directory name:") {
                                            if !name.is_empty() {
                                                let current_dir_str = current_dir.to_string();
                                                let path = if current_dir_str == "/" {
                                                    format!("/{}", name)
                                                } else {
                                                    format!("{}/{}", current_dir_str, name)
                                                };
                                                gloo::console::log!(format!("📁 Creating directory: {}", path));
                                                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                    ClientMessage::CreateDir { uuid, path }
                                                ));
                                            }
                                        }
                                    }
                                })
                            }}
                        >
                            {"[📁] MKDIR"}
                        </button>
                        <label class="cyber-btn" style="padding: 0.25rem 0.5rem; font-size: 0.75rem; cursor: pointer;">
                            {"[📄] UPLOAD"}
                    <input 
                        type="file" 
                        style="display: none;"
                        onchange={{
                            let ws_ctx = ws_ctx.clone();
                            let current_dir = current_dir.clone();
                            Callback::from(move |e: Event| {
                                if let Ok(input) = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>() {
                                    if let Some(files) = input.files() {
                                        if let Some(file) = files.item(0) {
                                            let filename = file.name();
                                            // Build full path with current directory
                                            let filepath = if &*current_dir == "/" {
                                                filename.clone()
                                            } else {
                                                format!("{}/{}", current_dir.trim_end_matches('/'), filename)
                                            };
                                            gloo::console::log!("📤 Uploading file:", &filepath);
                                            gloo::console::log!("📁 Current dir:", &*current_dir);
                                            gloo::console::log!("🆔 App UUID:", uuid.to_string());
                                            
                                            let reader = FileReader::new().unwrap();
                                            let ws_ctx = ws_ctx.clone();
                                            let current_dir_str = current_dir.to_string();
                                            let filepath_clone = filepath.clone();
                                            
                                            let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                                                let filepath = filepath_clone.clone();
                                                let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                                                if let Ok(result) = reader.result() {
                                                    if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                                                        let array = js_sys::Uint8Array::new(&array_buffer);
                                                        let data = array.to_vec();
                                                        
                                                        // Upload the file
                                                        gloo::console::log!(format!("📦 Sending UploadFile: uuid={}, filename={}, size={} bytes", 
                                                            uuid, &filepath, data.len()));
                                                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                            ClientMessage::UploadFile { 
                                                                uuid,
                                                                filename: filepath.clone(),
                                                                data
                                                            }
                                                        ));
                                                        
                                                        // Request updated file list
                                                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                            ClientMessage::ListFiles { 
                                                                uuid,
                                                                path: current_dir_str.clone()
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
                </div>
                
                // Path header - now below FILES:
                <div style="padding: 0.25rem 0.5rem; background: var(--void-black); border: 1px solid var(--grid-lines); margin-top: 0.5rem; font-size: 0.7rem; color: var(--cyber-pink); font-family: monospace; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;"
                     title={format!("[{}]", &*current_dir)}>
                    {format!("[{}]", &*current_dir)}
                </div>
            </div>
            
            // File list
            <div style="max-height: 200px; overflow-y: auto;">
                <div style="padding: 0 0.5rem;">
                    // RMDIR button when inside a directory
                    {if &*current_dir != "/" {
                        let ws_ctx_rmdir = ws_ctx.clone();
                        let current_dir_del = current_dir.clone();
                        html! {
                            <>
                                <div style="padding: 0.25rem 0; border-bottom: 1px solid var(--void-black);">
                                    <button
                                        onclick={Callback::from(move |_| {
                                            if web_sys::window().unwrap().confirm_with_message(&format!("D3L3T3 CURR3NT D1R3CT0RY {}?", &*current_dir_del)).unwrap_or(false) {
                                                ws_ctx_rmdir.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                                                    ClientMessage::DeleteDir { uuid, path: (*current_dir_del).clone() }
                                                ));
                                            }
                                        })}
                                        style="padding: 0.125rem 0.25rem; font-size: 0.65rem; background: var(--void-black); border: 1px solid var(--grid-lines); color: var(--error-red); cursor: pointer; width: 100%;"
                                        class="hover:border-red-500 hover:text-red-400"
                                    >
                                        {"[RMDIR THIS DIR]"}
                                    </button>
                                </div>
                                // Parent directory navigation [..]
                                <div style="padding: 0.25rem 0; border-bottom: 1px solid var(--void-black);">
                                    <div 
                                        style="display: flex; align-items: center; font-size: 0.75rem; cursor: pointer; color: var(--cyber-cyan);"
                                        onclick={on_navigate_parent.clone()}
                                    >
                                        <span style="flex: 1;">
                                            {"📁 [..]"}
                                        </span>
                                    </div>
                                </div>
                            </>
                        }
                    } else {
                        html! {}
                    }}
                    
                    // Files and directories
                    {if files.is_empty() && &*current_dir != "/" {
                        html! {
                            <div style="padding: 0.5rem 0; color: var(--text-muted); font-size: 0.75rem;">
                                {"Empty directory"}
                            </div>
                        }
                    } else {
                        html! {
                            <>
                                {for files.iter().map(|file| {
                                    let on_nav = on_navigate_dir.clone();
                                    let file_path = file.path.clone();
                                    html! {
                                        <FileEntry
                                            name={file.name.clone()}
                                            is_dir={file.is_dir}
                                            is_parent={false}
                                            size={file.size}
                                            path={file.path.clone()}
                                            app_uuid={uuid}
                                            on_navigate={Callback::from(move |_| on_nav.emit(file_path.clone()))}
                                        />
                                    }
                                })}
                            </>
                        }
                    }}
                </div>
            </div>
        </div>
    }
}

#[derive(Properties, Clone, PartialEq)]
struct FileEntryProps {
    name: String,
    is_dir: bool,
    is_parent: bool,
    size: u64,
    path: String,
    app_uuid: Uuid,
    on_navigate: Callback<()>,
}

#[function_component(FileEntry)]
fn file_entry(props: &FileEntryProps) -> Html {
    let ws_ctx = use_websocket();
    let app_ctx = use_app_context();
    
    let size_str = if props.is_dir { 
        "-".to_string() 
    } else { 
        format_file_size(props.size) 
    };
    
    let icon = if props.is_dir { "📁" } else { "📄" };
    let color = if props.is_dir { "var(--cyber-cyan)" } else { "var(--text-primary)" };
    
    html! {
        <div style="padding: 0.25rem 0; border-bottom: 1px solid var(--void-black);">
            <div 
                style={format!("display: flex; justify-content: space-between; align-items: center; font-size: 0.75rem; gap: 0.5rem; {}",
                    if props.is_dir { "cursor: pointer;" } else { "" }
                )}
                onclick={if props.is_dir {
                    let on_nav = props.on_navigate.clone();
                    Callback::from(move |_| on_nav.emit(()))
                } else {
                    Callback::from(|_| {})
                }}
                title={props.name.clone()}
            >
                <span style={format!("color: {}; flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; transition: text-shadow 0.2s;", color)}
                      class={if props.is_dir { "hover-glow-cyan" } else { "" }}>
                    {icon}{" "}{&props.name}
                </span>
                <span style="color: var(--text-muted); flex-shrink: 0; font-size: 0.65rem;">
                    {size_str}
                </span>
            </div>
            
            // File actions only (no dir actions here)
            {if !props.is_dir {
                let uuid = props.app_uuid;
                let filename = props.path.clone();
                let filename_show = filename.clone();
                let filename_dl = filename.clone();
                let filename_del = filename.clone();
                let ws_ctx_show = ws_ctx.clone();
                let ws_ctx_dl = ws_ctx.clone();
                let ws_ctx_del = ws_ctx.clone();
                
                html! {
                    <div style="display: flex; gap: 0.25rem; margin-top: 0.25rem;">
                        <button
                            onclick={Callback::from(move |_| {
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
}