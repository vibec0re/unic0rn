use yew::prelude::*;

#[function_component(Sidebar)]
pub fn sidebar() -> Html {
    html! {
        <div class="cyber-panel h-full p-4">
            <h2 class="text-xl text-cyan-400 mb-4">{"Apps"}</h2>
        </div>
    }
}