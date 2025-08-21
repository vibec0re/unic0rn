use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct TerminalProps {
    pub app_id: uuid::Uuid,
}

#[function_component(Terminal)]
pub fn terminal(props: &TerminalProps) -> Html {
    let terminal_ref = use_node_ref();
    
    html! {
        <div class="terminal-container" ref={terminal_ref}>
            <div class="text-green-400">
                {format!("Terminal for {}", props.app_id)}
            </div>
        </div>
    }
}