use yew::prelude::*;
use web_sys::{DragEvent, File};

#[hook]
pub fn use_file_drop() -> (bool, Callback<DragEvent>, Callback<DragEvent>, Callback<DragEvent>) {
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
        Callback::from(move |e: DragEvent| {
            e.prevent_default();
            is_dragging.set(false);
        })
    };
    
    (*is_dragging, on_drag_over, on_drag_leave, on_drop)
}