use yew::prelude::*;
use yew_router::prelude::*;

use crate::router::{Route, switch};
use crate::contexts::providers::AppProviders;

#[function_component(App)]
pub fn app() -> Html {
    html! {
        <>
            <div class="scanline"></div>
            <BrowserRouter>
                <AppProviders>
                    <Switch<Route> render={switch} />
                </AppProviders>
            </BrowserRouter>
        </>
    }
}