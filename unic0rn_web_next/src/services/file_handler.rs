use web_sys::{File, FileReader};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use yew::Callback;

pub struct FileHandlerService;

impl FileHandlerService {
    pub fn read_file(file: File, callback: Callback<Vec<u8>>) {
        let reader = FileReader::new().unwrap();
        
        let reader_clone = reader.clone();
        let onload = Closure::wrap(Box::new(move |_| {
            if let Ok(result) = reader_clone.result() {
                if let Some(buffer) = result.dyn_ref::<js_sys::ArrayBuffer>() {
                    let array = js_sys::Uint8Array::new(buffer);
                    let bytes = array.to_vec();
                    callback.emit(bytes);
                }
            }
        }) as Box<dyn FnMut(web_sys::Event)>);
        
        reader.set_onload(Some(onload.as_ref().unchecked_ref()));
        let _ = reader.read_as_array_buffer(&file);
        onload.forget();
    }
    
    pub fn validate_file(file: &File) -> bool {
        let name = file.name();
        name.ends_with(".wasm") || name.ends_with(".py")
    }
}