use yew::prelude::*;
use crate::contexts::use_websocket;

#[function_component(ConnectionStatus)]
pub fn connection_status() -> Html {
    let ws_ctx = use_websocket();
    
    html! {
        <span class="app-view-connection-status">
            {if ws_ctx.connected { 
                html! { <span class="status-connected">{"⚡CONNECTED"}</span> }
            } else { 
                html! { <span class="status-offline">{"⚠ OFFLINE"}</span> }
            }}
        </span>
    }
}