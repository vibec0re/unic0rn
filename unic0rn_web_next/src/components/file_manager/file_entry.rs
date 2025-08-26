use yew::prelude::*;
use uuid::Uuid;
use crate::components::file_manager::FileActions;

#[derive(Properties, Clone, PartialEq)]
pub struct FileEntryProps {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub path: String,
    pub app_uuid: Uuid,
    pub on_navigate: Callback<String>,
    pub on_show: Callback<String>,
    pub on_download: Callback<String>,
    pub on_delete: Callback<String>,
}

#[function_component(FileEntry)]
pub fn file_entry(props: &FileEntryProps) -> Html {
    let size_str = if props.is_dir { 
        "-".to_string() 
    } else { 
        format_file_size(props.size) 
    };
    
    let icon = if props.is_dir { 
        "📁" 
    } else {
        match props.name.split('.').last() {
            Some("rs") => "🦀",
            Some("py") => "🐍",
            Some("js") | Some("ts") => "📜",
            Some("wasm") => "🦄",
            Some("toml") | Some("yaml") | Some("json") => "⚙️",
            Some("md") | Some("txt") => "📝",
            Some("png") | Some("jpg") | Some("jpeg") | Some("gif") => "🖼️",
            _ => "📄",
        }
    };
    
    let on_click = if props.is_dir {
        let path = props.path.clone();
        let callback = props.on_navigate.clone();
        Some(Callback::from(move |_| callback.emit(path.clone())))
    } else {
        None
    };
    
    html! {
        <div class="file-entry">
            <div 
                class={if props.is_dir { "file-entry-row dir" } else { "file-entry-row" }}
                onclick={on_click}
                title={props.name.clone()}
            >
                <span class={if props.is_dir { "file-entry-name dir hover-glow-cyan" } else { "file-entry-name file" }}>
                    {icon}{" "}{&props.name}
                </span>
                <span class="file-entry-size">
                    {size_str}
                </span>
            </div>
            
            {if !props.is_dir {
                html! {
                    <FileActions
                        uuid={props.app_uuid}
                        filename={props.path.clone()}
                        on_show={props.on_show.clone()}
                        on_download={props.on_download.clone()}
                        on_delete={props.on_delete.clone()}
                    />
                }
            } else {
                html! {}
            }}
        </div>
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