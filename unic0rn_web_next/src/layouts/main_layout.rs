use yew::prelude::*;
use crate::components::{Header, StatusBar};

#[derive(Properties, PartialEq)]
pub struct MainLayoutProps {
    pub children: Children,
}

#[function_component(MainLayout)]
pub fn main_layout(props: &MainLayoutProps) -> Html {
    html! {
        <div class="flex flex-col h-screen w-screen overflow-hidden">
            <Header />
            
            <main class="flex-1 overflow-auto cyber-fade-in">
                { props.children.clone() }
            </main>
            
            <StatusBar />
        </div>
    }
}