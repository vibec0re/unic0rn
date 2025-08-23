use yew::prelude::*;
use uuid::Uuid;

// Start Button Component
#[derive(Properties, Clone, PartialEq)]
pub struct StartButtonProps {
    pub on_click: Callback<()>,
}

#[function_component(StartButton)]
pub fn start_button(props: &StartButtonProps) -> Html {
    let onclick = {
        let callback = props.on_click.clone();
        Callback::from(move |_| callback.emit(()))
    };
    
    html! {
        <button
            onclick={onclick}
            class="cyber-btn success controls-btn"
        >
            {"[▶] RUN"}
        </button>
    }
}

// Stop Button Component
#[derive(Properties, Clone, PartialEq)]
pub struct StopButtonProps {
    pub on_click: Callback<()>,
}

#[function_component(StopButton)]
pub fn stop_button(props: &StopButtonProps) -> Html {
    let onclick = {
        let callback = props.on_click.clone();
        Callback::from(move |_| callback.emit(()))
    };
    
    html! {
        <button
            onclick={onclick}
            class="cyber-btn danger controls-btn"
        >
            {"[■] STOP"}
        </button>
    }
}

// Delete Button Component
#[derive(Properties, Clone, PartialEq)]
pub struct DeleteButtonProps {
    pub on_click: Callback<()>,
}

#[function_component(DeleteButton)]
pub fn delete_button(props: &DeleteButtonProps) -> Html {
    let onclick = {
        let callback = props.on_click.clone();
        Callback::from(move |_| {
            if web_sys::window().unwrap()
                .confirm_with_message("D3L3T3 TH1S 4PP F0R3V3R?")
                .unwrap_or(false) 
            {
                callback.emit(())
            }
        })
    };
    
    html! {
        <button
            onclick={onclick}
            class="cyber-btn danger controls-btn"
        >
            {"[🗑] DELETE"}
        </button>
    }
}

// Update Button Component
#[derive(Properties, Clone, PartialEq)]
pub struct UpdateButtonProps {
    pub uuid: Uuid,
    pub on_update: Callback<Vec<u8>>,
}

#[function_component(UpdateButton)]
pub fn update_button(props: &UpdateButtonProps) -> Html {
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::FileReader;
    
    let on_update = props.on_update.clone();
    let _uuid = props.uuid;
    
    let onchange = Callback::from(move |e: Event| {
        if let Ok(input) = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>() {
            if let Some(files) = input.files() {
                if let Some(file) = files.item(0) {
                    let reader = FileReader::new().unwrap();
                    let on_update = on_update.clone();
                    
                    let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                        let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                        if let Ok(result) = reader.result() {
                            if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                                let array = js_sys::Uint8Array::new(&array_buffer);
                                let wasm = array.to_vec();
                                on_update.emit(wasm);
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
        <label class="cyber-btn controls-upload-label">
            {"[⚡] UPDATE"}
            <input
                type="file"
                accept=".wasm"
                class="controls-upload-input"
                onchange={onchange}
            />
        </label>
    }
}