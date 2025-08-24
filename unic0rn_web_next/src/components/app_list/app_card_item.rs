use yew::prelude::*;
use uuid::Uuid;
use unic0rn_data::{AppInfo, AppStatus, RuntimeSelection};
use unic0rn_data::ResourceStats as AppMetrics;

#[derive(Properties, Clone)]
pub struct AppCardItemProps {
    pub app: AppInfo,
    pub is_selected: bool,
    pub metrics: Option<AppMetrics>,
    pub on_select: Callback<Uuid>,
}

impl PartialEq for AppCardItemProps {
    fn eq(&self, other: &Self) -> bool {
        self.app.metadata.uuid == other.app.metadata.uuid &&
        self.is_selected == other.is_selected
    }
}

#[function_component(AppCardItem)]
pub fn app_card_item(props: &AppCardItemProps) -> Html {
    let uuid = props.app.metadata.uuid;
    let on_click = {
        let callback = props.on_select.clone();
        Callback::from(move |_| callback.emit(uuid))
    };
    
    let status_icon = match &props.app.status {
        AppStatus::Running { .. } => "◆",
        AppStatus::Stopped => "◇",
        AppStatus::Crashed { .. } => "⚠",
        _ => "○",
    };
    
    let status_text = match &props.app.status {
        AppStatus::Running { .. } => "[RUNNING]",
        AppStatus::Stopped => "[STOPPED]",
        AppStatus::Crashed { .. } => "[CRASHED]",
        _ => "[UNKNOWN]",
    };
    
    let status_class = match &props.app.status {
        AppStatus::Running { .. } => "text-green",
        AppStatus::Stopped => "text-muted",
        AppStatus::Starting | AppStatus::Stopping => "text-amber",
        AppStatus::Crashed { .. } => "text-red",
    };
    
    html! {
        <div
            class="app-card hover:border-cyan-500"
            onclick={on_click}
        >
            <div class="app-card-body">
                <span class={status_class}>{status_icon}</span>
                <div class="app-card-info">
                    <div class={if props.is_selected { "app-card-name selected" } else { "app-card-name" }}>
                        {&props.app.metadata.about.name}
                        {render_runtime_badge(&props.app.metadata.runtime_selection)}
                    </div>
                    <div class="app-card-author">
                        {format!("by {}", &props.app.metadata.about.author)}
                    </div>
                </div>
                <div class="app-card-status">
                    {status_text}
                    {if let Some(metrics) = &props.metrics {
                        let runtime_secs = metrics.wall_time_ms / 1000;
                        let runtime_str = format_runtime(runtime_secs);
                        html! {
                            <div class="app-card-metrics">
                                {format!("MEM: {:.1}M", metrics.memory_bytes as f64 / 1_048_576.0)}
                                <br/>
                                {format!("TIME: {}", runtime_str)}
                            </div>
                        }
                    } else {
                        html! {}
                    }}
                </div>
            </div>
        </div>
    }
}

fn format_runtime(runtime_secs: u64) -> String {
    if runtime_secs < 60 {
        format!("{}s", runtime_secs)
    } else if runtime_secs < 3600 {
        format!("{}m{}s", runtime_secs / 60, runtime_secs % 60)
    } else {
        format!("{}h{}m", runtime_secs / 3600, (runtime_secs % 3600) / 60)
    }
}

fn render_runtime_badge(runtime: &RuntimeSelection) -> Html {
    let icon = runtime.icon();
    let title = runtime.display_name();
    
    html! {
        <span class="app-card-runtime-icon" title={title}>
            {icon}
        </span>
    }
}