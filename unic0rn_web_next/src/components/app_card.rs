use yew::prelude::*;
use crate::types::{AppInfo, AppStatus};
use crate::contexts::use_app_context;

#[derive(Properties, Clone)]
pub struct AppCardProps {
    pub app: AppInfo,
    pub is_selected: bool,
    pub on_click: Callback<uuid::Uuid>,
}

impl PartialEq for AppCardProps {
    fn eq(&self, other: &Self) -> bool {
        self.app.metadata.uuid == other.app.metadata.uuid && 
        self.is_selected == other.is_selected
    }
}

#[function_component(AppCard)]
pub fn app_card(props: &AppCardProps) -> Html {
    let app_ctx = use_app_context();
    let is_hovering = use_state(|| false);
    
    let on_mouse_enter = {
        let is_hovering = is_hovering.clone();
        Callback::from(move |_| is_hovering.set(true))
    };
    
    let on_mouse_leave = {
        let is_hovering = is_hovering.clone();
        Callback::from(move |_| is_hovering.set(false))
    };
    
    let on_click = {
        let on_click = props.on_click.clone();
        let uuid = props.app.metadata.uuid;
        Callback::from(move |_| on_click.emit(uuid))
    };
    
    let (status_color, status_text) = match &props.app.status {
        AppStatus::Running { .. } => ("text-green-400", "Running"),
        AppStatus::Stopped => ("text-gray-400", "Stopped"),
        AppStatus::Starting => ("text-yellow-400", "Starting"),
        AppStatus::Stopping => ("text-yellow-400", "Stopping"),
        AppStatus::Crashed { .. } => ("text-red-400", "Crashed"),
    };
    
    let status_icon = match &props.app.status {
        AppStatus::Running { .. } => "▶",
        AppStatus::Stopped => "■",
        AppStatus::Starting => "⏳",
        AppStatus::Stopping => "⏸",
        AppStatus::Crashed { .. } => "⚠",
    };
    
    let is_running = matches!(props.app.status, AppStatus::Running { .. });
    
    // Get metrics if available
    let metrics = app_ctx.metrics.get(&props.app.metadata.uuid);
    
    html! {
        <div 
            class={classes!(
                "app-card",
                props.is_selected.then_some("selected"),
                is_running.then_some("running"),
                (*is_hovering).then_some("neon-glow")
            )}
            onclick={on_click}
            onmouseenter={on_mouse_enter}
            onmouseleave={on_mouse_leave}
        >
            <div class="flex justify-between items-start mb-2">
                <h3 class="text-lg font-bold text-cyan-400 truncate">
                    {&props.app.metadata.about.name}
                </h3>
                <span class={classes!("text-xl", status_color)}>
                    {status_icon}
                </span>
            </div>
            
            <div class="text-xs text-gray-500 mb-2">
                {format!("UUID: {}...", &props.app.metadata.uuid.to_string()[..8])}
            </div>
            
            <div class="flex justify-between items-center">
                <span class={classes!("text-sm", status_color)}>
                    {status_text}
                </span>
                
                {if &props.app.metadata.run_group != "~SYS" {
                    html! {
                        <span class="text-xs text-purple-400">
                            {format!("[{}]", &props.app.metadata.run_group)}
                        </span>
                    }
                } else {
                    html! {}
                }}
            </div>
            
            {if let Some(metrics) = metrics {
                html! {
                    <div class="mt-2 pt-2 border-t border-gray-700">
                        <div class="flex justify-between text-xs">
                            <span>{"CPU:"}</span>
                            <span class="text-green-400">
                                {format!("{}ms", metrics.cpu_time_ms)}
                            </span>
                        </div>
                        <div class="flex justify-between text-xs">
                            <span>{"MEM:"}</span>
                            <span class={mem_color(metrics.memory_bytes as f32)}>
                                {format!("{:.1}MB", metrics.memory_bytes as f32 / 1024.0 / 1024.0)}
                            </span>
                        </div>
                    </div>
                }
            } else {
                html! {}
            }}
        </div>
    }
}

fn mem_color(bytes: f32) -> &'static str {
    let mb = bytes / 1024.0 / 1024.0;
    if mb > 100.0 {
        "text-red-400"
    } else if mb > 50.0 {
        "text-yellow-400"
    } else {
        "text-green-400"
    }
}