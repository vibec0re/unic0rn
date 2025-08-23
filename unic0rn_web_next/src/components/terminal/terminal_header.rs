use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct TerminalHeaderProps {
    pub title: String,
    pub on_clear: Callback<()>,
}

#[function_component(TerminalHeader)]
pub fn terminal_header(props: &TerminalHeaderProps) -> Html {
    let on_clear = {
        let callback = props.on_clear.clone();
        Callback::from(move |_| callback.emit(()))
    };
    
    html! {
        <div class="terminal-panel-header">
            <span class="terminal-panel-title">
                {&props.title}
            </span>
            <button 
                onclick={on_clear}
                class="cyber-btn terminal-clear-btn"
            >
                {"[CL34R]"}
            </button>
        </div>
    }
}