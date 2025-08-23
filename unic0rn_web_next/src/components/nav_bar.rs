use yew::prelude::*;
use crate::components::ConnectionStatus;

#[function_component(NavBar)]
pub fn nav_bar() -> Html {
    html! {
        <nav class="app-view-nav">
            <div class="app-view-nav-content">
                <div class="app-view-nav-left">
                    <span class="app-view-title">
                        {"⟪ UN1C0RN_v4.2.0 ⟫"}
                    </span>
                    <span class="app-view-version">
                        {"█████████████████"}
                    </span>
                </div>
                <div class="app-view-nav-right">
                    <span class="app-view-app-count">
                        {"⟦SYSTEM::ONLINE⟧"}
                    </span>
                    <ConnectionStatus />
                </div>
            </div>
        </nav>
    }
}