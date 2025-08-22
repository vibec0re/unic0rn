use yew::prelude::*;
use web_sys::{DragEvent, File};

#[derive(Properties, PartialEq)]
pub struct FileUploadProps {
    pub on_file: Callback<File>,
}

#[function_component(FileUpload)]
pub fn file_upload(props: &FileUploadProps) -> Html {
    let is_dragging = use_state(|| false);
    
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
        let on_file = props.on_file.clone();
        Callback::from(move |e: DragEvent| {
            e.prevent_default();
            is_dragging.set(false);
            
            if let Some(dt) = e.data_transfer() {
                if let Some(files) = dt.files() {
                    if let Some(file) = files.get(0) {
                        on_file.emit(file);
                    }
                }
            }
        })
    };
    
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
            <div class="text-4xl mb-4">{"📦"}</div>
            <p class="text-cyan-400">{"Drop WASM or Python files here"}</p>
            <p class="text-gray-500 text-sm mt-2">{"or click to browse"}</p>
        </div>
    }
}