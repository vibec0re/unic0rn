use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct TerminalViewProps {
    #[prop_or_default]
    pub app_id: Option<String>,
}

#[function_component(TerminalView)]
pub fn terminal_view(props: &TerminalViewProps) -> Html {
    html! {
        <div class="p-4 h-full">
            <div class="terminal-container h-full">
                <div class="text-green-400 p-4">
                    {"Terminal View"}
                    {if let Some(id) = &props.app_id {
                        html! { <p>{format!(" for app: {}", id)}</p> }
                    } else {
                        html! {}
                    }}
                </div>
            </div>
        </div>
    }
}