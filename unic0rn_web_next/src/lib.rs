#![allow(dead_code)]

use wasm_bindgen::prelude::*;

mod app;
mod router;
mod components;
mod contexts;
mod pages;
mod types;

use app::App;

#[wasm_bindgen(start)]
pub fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    yew::Renderer::<App>::new().render();
}

#[wasm_bindgen]
pub fn run_app() {
    main();
}
