use yew::prelude::*;

#[hook]
pub fn use_websocket_connection() -> bool {
    let connected = use_state(|| false);
    *connected
}