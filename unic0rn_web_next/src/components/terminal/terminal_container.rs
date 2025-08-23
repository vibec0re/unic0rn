use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct TerminalContainerProps {
    pub id: String,
}

#[function_component(TerminalContainer)]
pub fn terminal_container(props: &TerminalContainerProps) -> Html {
    html! {
        <div 
            id={props.id.clone()}
            class="terminal-xterm-container"
        />
    }
}