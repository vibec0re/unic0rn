use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct AppControlsProps {
    pub children: Children,
}

#[function_component(AppControls)]
pub fn app_controls(props: &AppControlsProps) -> Html {
    html! {
        <div class="controls-content">
            { for props.children.iter() }
        </div>
    }
}