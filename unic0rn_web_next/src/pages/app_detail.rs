use yew::prelude::*;
use uuid::Uuid;

#[derive(Properties, PartialEq)]
pub struct AppDetailProps {
    pub app_id: String,
}

#[function_component(AppDetail)]
pub fn app_detail(props: &AppDetailProps) -> Html {
    let app_uuid = Uuid::parse_str(&props.app_id).ok();
    
    html! {
        <div class="p-4">
            <h1 class="text-2xl text-cyan-400 neon-text mb-4">
                {"App Detail"}
            </h1>
            <p class="text-gray-400">
                {format!("Viewing app: {:?}", app_uuid)}
            </p>
        </div>
    }
}