use yew::prelude::*;
use yew_router::prelude::*;

use crate::router::Route;
use crate::contexts::use_websocket;

#[derive(Properties, PartialEq)]
pub struct HeaderProps {
    #[prop_or_default]
    pub title: String,
}

#[function_component(Header)]
pub fn header(props: &HeaderProps) -> Html {
    let ws_ctx = use_websocket();
    let navigator = use_navigator().unwrap();
    
    let title = if props.title.is_empty() {
        "🦄 UN1C0RN_W3B_2.0".to_string()
    } else {
        props.title.clone()
    };
    
    let connection_status = if ws_ctx.connected {
        html! { 
            <span class="text-green-400 neon-text">
                {"[ONLINE]"}
            </span>
        }
    } else {
        html! { 
            <span class="text-red-400 flicker">
                {"[OFFLINE]"}
            </span>
        }
    };
    
    let on_logo_click = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            navigator.push(&Route::Dashboard);
        })
    };

    html! {
        <header class="v1b3-header">
            <div class="flex items-center gap-4">
                <h1 
                    class="v1b3-title cursor-pointer glitch-hover"
                    onclick={on_logo_click}
                >
                    {title}
                </h1>
                {connection_status}
            </div>
            
            <div class="flex items-center gap-2">
                <button 
                    class="cyber-btn"
                    onclick={Callback::from(move |_| {
                        navigator.push(&Route::Dashboard);  // Just stay on main view
                    })}
                >
                    {"⚙️"}
                </button>
            </div>
        </header>
    }
}