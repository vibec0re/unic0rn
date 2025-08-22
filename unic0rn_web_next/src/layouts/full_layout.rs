use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FullLayoutProps {
    pub children: Children,
}

#[function_component(FullLayout)]
pub fn full_layout(props: &FullLayoutProps) -> Html {
    html! {
        <div class="h-screen w-screen overflow-hidden">
            { props.children.clone() }
        </div>
    }
}