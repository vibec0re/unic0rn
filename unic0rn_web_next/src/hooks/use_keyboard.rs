use yew::prelude::*;
use web_sys::KeyboardEvent;
use wasm_bindgen::{JsCast, closure::Closure};

#[hook]
pub fn use_keyboard_shortcuts() {
    use_effect(|| {
        let handler = Closure::wrap(Box::new(move |e: KeyboardEvent| {
            if e.ctrl_key() && e.key() == "k" {
                e.prevent_default();
                gloo::console::log!("Ctrl+K pressed!");
            }
        }) as Box<dyn FnMut(KeyboardEvent)>);
        
        if let Some(window) = web_sys::window() {
            let _ = window.add_event_listener_with_callback(
                "keydown",
                handler.as_ref().unchecked_ref()
            );
        }
        
        move || {
            drop(handler);
        }
    });
}