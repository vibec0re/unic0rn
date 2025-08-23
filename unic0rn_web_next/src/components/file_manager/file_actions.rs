use yew::prelude::*;
use uuid::Uuid;

#[derive(Properties, Clone, PartialEq)]
pub struct FileActionsProps {
    pub uuid: Uuid,
    pub filename: String,
    pub on_show: Callback<String>,
    pub on_download: Callback<String>,
    pub on_delete: Callback<String>,
}

#[function_component(FileActions)]
pub fn file_actions(props: &FileActionsProps) -> Html {
    let filename_show = props.filename.clone();
    let filename_dl = props.filename.clone();
    let filename_del = props.filename.clone();
    
    let on_show = {
        let callback = props.on_show.clone();
        Callback::from(move |_| callback.emit(filename_show.clone()))
    };
    
    let on_download = {
        let callback = props.on_download.clone();
        Callback::from(move |_| callback.emit(filename_dl.clone()))
    };
    
    let on_delete = {
        let callback = props.on_delete.clone();
        let filename = filename_del.clone();
        Callback::from(move |_| {
            if web_sys::window().unwrap()
                .confirm_with_message(&format!("D3L3T3 F1L3 {}?", &filename))
                .unwrap_or(false) 
            {
                callback.emit(filename.clone())
            }
        })
    };
    
    html! {
        <div class="file-entry-actions">
            <button
                onclick={on_show}
                class="file-entry-action-btn show hover:border-green-500 hover:text-green-400"
            >
                {"SHOW"}
            </button>
            <button
                onclick={on_download}
                class="file-entry-action-btn save hover:border-cyan-500 hover:text-cyan-400"
            >
                {"SAVE"}
            </button>
            <button
                onclick={on_delete}
                class="file-entry-action-btn delete hover:border-red-500 hover:text-red-400"
            >
                {"D3L"}
            </button>
        </div>
    }
}