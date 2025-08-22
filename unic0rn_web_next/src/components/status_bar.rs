use yew::prelude::*;
use crate::contexts::{use_app_context, use_websocket, use_rungroup_context};

#[function_component(StatusBar)]
pub fn status_bar() -> Html {
    let app_ctx = use_app_context();
    let ws_ctx = use_websocket();
    let rungroup_ctx = use_rungroup_context();
    
    let app_count = app_ctx.apps.len();
    let running_count = app_ctx.apps.iter()
        .filter(|app| matches!(app.status, crate::types::AppStatus::Running { .. }))
        .count();
    
    let connection_indicator = if ws_ctx.connected {
        html! {
            <div class="status-item">
                <div class="status-indicator online"></div>
                <span class="text-green-400">{"CONNECTED"}</span>
            </div>
        }
    } else {
        html! {
            <div class="status-item">
                <div class="status-indicator offline"></div>
                <span class="text-red-400">{"DISCONNECTED"}</span>
            </div>
        }
    };
    
    let group_status = if let Some(group) = &rungroup_ctx.selected_group {
        html! {
            <div class="status-item">
                <span class="text-purple-400">{format!("[GROUP: {}]", group)}</span>
            </div>
        }
    } else {
        html! {}
    };

    html! {
        <div class="status-bar">
            <div class="flex items-center gap-4">
                {connection_indicator}
                
                <div class="status-item">
                    <span>{format!("APPS: {}", app_count)}</span>
                </div>
                
                <div class="status-item">
                    <span class="text-green-400">{format!("RUNNING: {}", running_count)}</span>
                </div>
                
                {group_status}
            </div>
            
            <div class="status-item">
                <span class="text-muted">{"v2.0.0 | V1B3C0R3"}</span>
            </div>
        </div>
    }
}