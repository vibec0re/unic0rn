use yew::prelude::*;

#[derive(Clone, PartialEq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
}

#[derive(Properties, Clone, PartialEq)]
pub struct CyberButtonProps {
    pub label: String,
    #[prop_or_default]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub icon: Option<String>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub full_width: bool,
    #[prop_or_default]
    pub onclick: Option<Callback<MouseEvent>>,
}

#[function_component(CyberButton)]
pub fn cyber_button(props: &CyberButtonProps) -> Html {
    let variant_class = match props.variant {
        ButtonVariant::Default => "cyber-btn",
    };
    
    let width_class = if props.full_width { " w-100" } else { "" };
    let class = format!("{}{}", variant_class, width_class);
    
    let onclick = props.onclick.clone().unwrap_or_else(|| Callback::from(|_| {}));
    
    html! {
        <button
            class={class}
            disabled={props.disabled}
            onclick={onclick}
        >
            {if let Some(icon) = &props.icon {
                html! { <span class="btn-icon">{icon}{" "}</span> }
            } else {
                html! {}
            }}
            {&props.label}
        </button>
    }
}