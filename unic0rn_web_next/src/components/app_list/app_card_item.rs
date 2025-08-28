use yew::prelude::*;
use uuid::Uuid;
use unic0rn_data::{AppInfo, AppStatus, RuntimeSelection};
use unic0rn_data::ResourceStats as AppMetrics;

#[derive(Properties, Clone, PartialEq)]
pub struct AppCardItemProps {
    pub app: AppInfo,
    pub is_selected: bool,
    pub metrics: Option<AppMetrics>,
    pub on_select: Callback<Uuid>,
}

#[function_component(AppCardItem)]
pub fn app_card_item(props: &AppCardItemProps) -> Html {
    let uuid = props.app.metadata.uuid;
    let on_click = {
        let callback = props.on_select.clone();
        Callback::from(move |_| callback.emit(uuid))
    };
    
    // Status icon and class (always use ● with different colors)
    let (status_icon, status_class) = match &props.app.status {
        AppStatus::Running { .. } => ("●", "running"),
        AppStatus::Stopped => ("●", "stopped"),
        AppStatus::Starting => ("●", "starting"),
        AppStatus::Stopping => ("●", "stopping"),
        AppStatus::Crashed { .. } => ("●", "crashed"),
    };
    
    // Status text
    let status_text = match &props.app.status {
        AppStatus::Running { .. } => "RUNNING",
        AppStatus::Stopped => "STOPPED",
        AppStatus::Starting => "STARTING",
        AppStatus::Stopping => "STOPPING",
        AppStatus::Crashed { .. } => "CRASHED",
    };
    
    // Card state class
    let card_class = {
        let mut classes = vec!["app-card"];
        match &props.app.status {
            AppStatus::Running { .. } => classes.push("running"),
            AppStatus::Crashed { .. } => classes.push("crashed"),
            _ => {}
        }
        if props.is_selected {
            classes.push("selected");
        }
        classes.join(" ")
    };
    
    // Runtime type class (no emoji)
    let (type_class, type_label) = match &props.app.metadata.runtime_selection {
        RuntimeSelection::Native => ("wasm", "WASM"),
        RuntimeSelection::Python { .. } => ("python", "PY"),
        RuntimeSelection::Ruby { .. } => ("ruby", "RB"),
        RuntimeSelection::Node { .. } => ("node", "JS"),
        RuntimeSelection::Auto => ("auto", "AUTO"),
    };
    
    // Format uptime
    let uptime_str = if let Some(metrics) = &props.metrics {
        let runtime_secs = metrics.wall_time_ms / 1000;
        format_runtime(runtime_secs)
    } else {
        String::from("--")
    };
    
    html! {
        <div class={card_class} onclick={on_click}>
            // Header with status icon and name
            <div class="app-card__header">
                <div class="app-card__title-group">
                    <span class={format!("app-card__status-icon {}", status_class)}>
                        {status_icon}
                    </span>
                    <span class={if props.is_selected { "app-card__name selected" } else { "app-card__name" }}>
                        {&props.app.metadata.about.name}
                    </span>
                </div>
            </div>
            
            // Author line
            <div class="app-card__author">
                {format!("by {}", &props.app.metadata.about.author)}
            </div>
            
            // Divider
            <div class="app-card__divider"></div>
            
            // Metrics section with two rows
            <div class="app-card__metrics">
                // First row: VERSION and RUNTIME
                <div class="app-card__metric-row">
                    <div class="app-card__metric">
                        <span class="app-card__metric-label">{"VERSION:"}</span>
                        <span class="app-card__metric-value">
                            {&props.app.metadata.about.version}
                        </span>
                    </div>
                    <div class="app-card__metric">
                        <span class="app-card__metric-label">{"RUNTIME:"}</span>
                        <span class={format!("app-card__metric-value runtime-type {}", type_class)}>
                            {type_label}
                        </span>
                    </div>
                </div>
                
                // Second row: STATUS and UPTIME
                <div class="app-card__metric-row">
                    <div class="app-card__metric">
                        <span class="app-card__metric-label">{"STATUS:"}</span>
                        <span class={format!("app-card__metric-value status {}", status_class)}>
                            {status_text}
                        </span>
                    </div>
                    <div class="app-card__metric">
                        <span class="app-card__metric-label">{"UPTIME:"}</span>
                        <span class="app-card__metric-value uptime">
                            {uptime_str}
                        </span>
                    </div>
                </div>
            </div>
        </div>
    }
}

fn format_runtime(runtime_secs: u64) -> String {
    if runtime_secs < 60 {
        format!("{}s", runtime_secs)
    } else if runtime_secs < 3600 {
        format!("{}m {}s", runtime_secs / 60, runtime_secs % 60)
    } else {
        let hours = runtime_secs / 3600;
        let minutes = (runtime_secs % 3600) / 60;
        format!("{}h {}m", hours, minutes)
    }
}