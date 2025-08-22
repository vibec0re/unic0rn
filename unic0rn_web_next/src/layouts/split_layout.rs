use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SplitLayoutProps {
    pub children: Children,
    pub sidebar: Html,
}

#[function_component(SplitLayout)]
pub fn split_layout(props: &SplitLayoutProps) -> Html {
    html! {
        <div class="flex h-full">
            <aside class="w-64 border-r border-gray-700">
                { props.sidebar.clone() }
            </aside>
            <main class="flex-1 overflow-auto">
                { props.children.clone() }
            </main>
        </div>
    }
}