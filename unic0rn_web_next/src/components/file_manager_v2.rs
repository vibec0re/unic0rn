use yew::prelude::*;
use uuid::Uuid;
use crate::types::ClientMessage;
use crate::contexts::{use_websocket, use_app_context};
use crate::components::file_manager::{FileHeader, DirectoryNavigator, FileEntry};

#[derive(Properties, Clone, PartialEq)]
pub struct FileManagerProps {
    pub app_uuid: Uuid,
}

#[function_component(FileManagerV2)]
pub fn file_manager_v2(props: &FileManagerProps) -> Html {
    let ws_ctx = use_websocket();
    let app_ctx = use_app_context();
    let current_dir = use_state(|| "/".to_string());
    let uuid = props.app_uuid;
    
    // Request files when directory changes
    {
        let ws_ctx = ws_ctx.clone();
        let current_dir = current_dir.clone();
        use_effect_with(current_dir.clone(), move |dir| {
            let path = (**dir).clone();
            gloo::console::log!(format!("📂 Requesting files at: {}", &path));
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::ListFiles { uuid, path }
            ));
            || {}
        });
    }
    
    // Get and sort files
    let mut files = app_ctx.app_files.get(&uuid).cloned().unwrap_or_default();
    files.sort_by(|a, b| {
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.cmp(&b.name)
        }
    });
    
    // Callbacks
    let on_create_dir = {
        let ws_ctx = ws_ctx.clone();
        Callback::from(move |path: String| {
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::CreateDir { uuid, path }
            ));
        })
    };
    
    let on_upload = {
        let ws_ctx = ws_ctx.clone();
        let current_dir_str = (*current_dir).clone();
        Callback::from(move |(filename, data): (String, Vec<u8>)| {
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::UploadFile { uuid, filename, data }
            ));
            // Refresh file list
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::ListFiles { uuid, path: current_dir_str.clone() }
            ));
        })
    };
    
    let on_navigate = {
        let current_dir = current_dir.clone();
        Callback::from(move |path: String| {
            current_dir.set(path);
        })
    };
    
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
    
    let on_delete_dir = {
        let ws_ctx = ws_ctx.clone();
        Callback::from(move |path: String| {
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::DeleteDir { uuid, path }
            ));
        })
    };
    
    // File action callbacks
    let on_show = {
        let ws_ctx = ws_ctx.clone();
        Callback::from(move |filename: String| {
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::DownloadFile { uuid, filename }
            ));
        })
    };
    
    let on_download = {
        let ws_ctx = ws_ctx.clone();
        let app_ctx = app_ctx.clone();
        Callback::from(move |filename: String| {
            app_ctx.dispatch(crate::contexts::AppAction::SetPendingDownload(uuid, filename.clone()));
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::DownloadFile { uuid, filename }
            ));
        })
    };
    
    let on_delete = {
        let ws_ctx = ws_ctx.clone();
        Callback::from(move |filename: String| {
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::DeleteFile { uuid, filename }
            ));
        })
    };
    
    html! {
        <div class="file-manager-container">
            <FileHeader
                current_dir={(*current_dir).clone()}
                on_create_dir={on_create_dir}
                on_upload={on_upload}
            />
            
            <div class="file-manager-list">
                <div class="file-manager-list-content">
                    <DirectoryNavigator
                        current_dir={(*current_dir).clone()}
                        app_uuid={uuid}
                        on_navigate_parent={on_navigate_parent}
                        on_delete_dir={on_delete_dir}
                    />
                    
                    {if files.is_empty() && &*current_dir != "/" {
                        html! {
                            <div class="file-manager-empty">
                                {"Empty directory"}
                            </div>
                        }
                    } else {
                        html! {
                            <>
                                {for files.iter().map(|file| {
                                    html! {
                                        <FileEntry
                                            name={file.name.clone()}
                                            is_dir={file.is_dir}
                                            size={file.size}
                                            path={file.path.clone()}
                                            app_uuid={uuid}
                                            on_navigate={on_navigate.clone()}
                                            on_show={on_show.clone()}
                                            on_download={on_download.clone()}
                                            on_delete={on_delete.clone()}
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