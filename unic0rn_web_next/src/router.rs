use yew::prelude::*;
use yew_router::prelude::*;

use crate::pages::AppView;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Dashboard,
    
    #[at("/app/:id")]
    AppDetail { id: String },
    
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(route: Route) -> Html {
    match route {
        Route::Dashboard => html! { <AppView /> },
        Route::AppDetail { id } => html! { <AppView app_id={Some(id)} /> },
        Route::NotFound => html! { <AppView /> },
    }
}