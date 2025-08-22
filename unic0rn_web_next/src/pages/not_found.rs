use yew::prelude::*;
use yew_router::prelude::*;
use crate::router::Route;

#[function_component(NotFound)]
pub fn not_found() -> Html {
    let navigator = use_navigator().unwrap();
    
    let on_home_click = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            navigator.push(&Route::Dashboard);
        })
    };
    
    html! {
        <div class="flex items-center justify-center h-full">
            <div class="text-center cyber-panel p-8">
                <div class="text-6xl mb-4 glitch">{"404"}</div>
                <h2 class="text-2xl text-red-400 neon-text mb-4">{"PAGE NOT FOUND"}</h2>
                <p class="text-gray-500 mb-6">{"The cyb3r void consumed this page..."}</p>
                <button 
                    class="cyber-btn primary"
                    onclick={on_home_click}
                >
                    {"← RETURN HOME"}
                </button>
            </div>
        </div>
    }
}