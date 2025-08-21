use yew::prelude::*;
use yew_router::prelude::*;

use crate::pages::{Dashboard, AppDetail, TerminalView, Settings, NotFound};

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Dashboard,
    
    #[at("/app/:id")]
    AppDetail { id: String },
    
    #[at("/terminal")]
    TerminalFullscreen,
    
    #[at("/terminal/:id")]
    AppTerminal { id: String },
    
    #[at("/settings")]
    Settings,
    
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(route: Route) -> Html {
    match route {
        Route::Dashboard => html! { <Dashboard /> },
        Route::AppDetail { id } => html! { <Dashboard app_id={Some(id)} /> },
        Route::TerminalFullscreen => html! { <TerminalView /> },
        Route::AppTerminal { id } => html! { <TerminalView app_id={id} /> },
        Route::Settings => html! { <Settings /> },
        Route::NotFound => html! { <NotFound /> },
    }
}