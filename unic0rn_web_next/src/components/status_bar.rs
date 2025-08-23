use yew::prelude::*;
use crate::components::RunGroupStatus;

#[function_component(StatusBar)]
pub fn status_bar() -> Html {
    html! {
        <footer class="navbar navbar-dark bg-black border-top border-secondary py-1">
            <div class="container-fluid justify-content-center">
                <div class="app-view-mottos">
                    <span class="motto-vibec0re">{"VIBEC0RE::ENGAGED"}</span>
                    <span class="motto-separator">{"│"}</span>
                    <span class="motto-ship">{"SHIP > PLAN"}</span>
                    <span class="motto-separator">{"│"}</span>
                    <span class="motto-code">{"CODE::CHEAP"}</span>
                    <span class="motto-separator">{"│"}</span>
                    <span class="motto-ideas">{"IDEAS::EXPENSIVE"}</span>
                    <span class="motto-separator">{"│"}</span>
                    <RunGroupStatus />
                    <span class="motto-version">{"v4.2.0"}</span>
                </div>
            </div>
        </footer>
    }
}