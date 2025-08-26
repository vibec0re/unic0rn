use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct FileHeaderProps {
    pub on_create_dir: Callback<String>,
    pub on_upload: Callback<(String, Vec<u8>)>,
    pub current_dir: String,
    pub title: String,
}

#[function_component(FileHeader)]
pub fn file_header(props: &FileHeaderProps) -> Html {
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::FileReader;
    
    let on_create_dir = {
        let callback = props.on_create_dir.clone();
        let current_dir = props.current_dir.clone();
        Callback::from(move |_| {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(name)) = window.prompt_with_message("Enter directory name:") {
                    if !name.is_empty() {
                        let path = if current_dir == "/" {
                            format!("/{}", name)
                        } else {
                            format!("{}/{}", current_dir, name)
                        };
                        callback.emit(path);
                    }
                }
            }
        })
    };
    
    let on_upload = props.on_upload.clone();
    let current_dir_for_upload = props.current_dir.clone();
    
    let onchange = Callback::from(move |e: Event| {
        if let Ok(input) = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>() {
            if let Some(files) = input.files() {
                if let Some(file) = files.item(0) {
                    let filename = file.name();
                    let filepath = if &*current_dir_for_upload == "/" {
                        filename.clone()
                    } else {
                        format!("{}/{}", current_dir_for_upload.trim_end_matches('/'), filename)
                    };
                    
                    let reader = FileReader::new().unwrap();
                    let on_upload = on_upload.clone();
                    let filepath_clone = filepath.clone();
                    
                    let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                        let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                        if let Ok(result) = reader.result() {
                            if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                                let array = js_sys::Uint8Array::new(&array_buffer);
                                let data = array.to_vec();
                                on_upload.emit((filepath_clone.clone(), data));
                            }
                        }
                    }) as Box<dyn FnMut(web_sys::Event)>);
                    
                    reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                    reader.read_as_array_buffer(&file).unwrap();
                    onload.forget();
                }
            }
        }
    });
    
    html! {
        <div class="file-manager-header">
            <div class="file-manager-header-row">
                <span class="file-manager-header-title">{&props.title}</span>
                <div class="file-manager-actions">
                    <button 
                        class="cyber-btn file-manager-btn"
                        onclick={on_create_dir}
                    >
                        {"📁 New Dir"}
                    </button>
                    <label class="cyber-btn file-manager-btn">
                        {"📤 Upload"}
                        <input 
                            type="file" 
                            class="file-manager-upload-input"
                            style="display: none;"
                            onchange={onchange}
                        />
                    </label>
                </div>
            </div>
            
            <div class="file-manager-path" title={format!("[{}]", &props.current_dir)}>
                {format!("[{}]", &props.current_dir)}
            </div>
        </div>
    }
}