use yew::prelude::*;
use uuid::Uuid;
use crate::types::AppStatus;

#[derive(Properties, Clone, PartialEq)]
pub struct AppControlButtonsProps {
    pub uuid: Uuid,
    pub is_running: bool,
    pub on_start: Callback<()>,
    pub on_stop: Callback<()>,
    pub on_delete: Callback<()>,
    pub on_update: Callback<()>,
}

#[function_component(AppControlButtons)]
pub fn app_control_buttons(props: &AppControlButtonsProps) -> Html {
    html! {
        <div class="controls-content">
            {if props.is_running {
                html! {
                    <button 
                        class="cyber-btn danger controls-btn"
                        onclick={props.on_stop.reform(|_| ())}
                    >
                        {"[◼] STOP"}
                    </button>
                }
            } else {
                html! {
                    <button 
                        class="cyber-btn success controls-btn"
                        onclick={props.on_start.reform(|_| ())}
                    >
                        {"[▶] START"}
                    </button>
                }
            }}
            
            <button 
                class="cyber-btn danger controls-btn"
                onclick={props.on_delete.reform(|_| ())}
            >
                {"[✕] DELETE"}
            </button>
            
            <button 
                class="cyber-btn primary controls-btn"
                onclick={props.on_update.reform(|_| ())}
            >
                {"[↻] UPDATE"}
            </button>
        </div>
    }
}