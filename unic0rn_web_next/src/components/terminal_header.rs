use yew::prelude::*;
use crate::types::AppInfo;

#[derive(Properties, Clone)]
pub struct TerminalHeaderProps {
    pub app: Option<AppInfo>,
}

impl PartialEq for TerminalHeaderProps {
    fn eq(&self, other: &Self) -> bool {
        match (&self.app, &other.app) {
            (None, None) => true,
            (Some(a), Some(b)) => a.metadata.uuid == b.metadata.uuid,
            _ => false,
        }
    }
}

#[function_component(TerminalHeader)]
pub fn terminal_header(props: &TerminalHeaderProps) -> Html {
    let clear_handler = Callback::from(move |_: MouseEvent| {
        gloo::console::log!("Clear terminal");
    });
    
    html! {
        <div class="terminal-panel-header">
            <span class="terminal-panel-title">
                {if let Some(app) = &props.app {
                    format!("⟦ {} ⟧", app.metadata.about.name)
                } else {
                    "⟦ TERMINAL ⟧".to_string()
                }}
            </span>
            <button 
                class="cyber-btn danger terminal-clear-btn"
                onclick={clear_handler}
            >
                {"CLEAR"}
            </button>
        </div>
    }
}