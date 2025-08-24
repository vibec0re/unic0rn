use yew::prelude::*;
use unic0rn_data::{AppInfo, AppStatus, RuntimeType};
use crate::contexts::use_app_context;

#[derive(Properties, Clone)]
pub struct AppSummaryProps {
    pub app: AppInfo,
}

impl PartialEq for AppSummaryProps {
    fn eq(&self, other: &Self) -> bool {
        self.app.metadata.uuid == other.app.metadata.uuid
    }
}

#[function_component(AppSummary)]
pub fn app_summary(props: &AppSummaryProps) -> Html {
    let app_ctx = use_app_context();
    let app = &props.app;
    let uuid = app.metadata.uuid;
    
    // Get metrics for this app
    let metrics = app_ctx.metrics.get(&uuid);
    
    html! {
        <div class="controls-summary">
            <div class="controls-summary-title">
                {format!("{}", app.metadata.about.name)}
            </div>
            <div class="controls-summary-stats">
                <div>
                    {"STATUS: "}
                    <span class={match app.status {
                        AppStatus::Running{..} => "controls-summary-status",
                        AppStatus::Stopped => "text-warning",
                        AppStatus::Crashed{..} => "text-danger",
                        AppStatus::Starting => "text-info",
                        AppStatus::Stopping => "text-warning"
                    }}>
                        {match &app.status {
                            AppStatus::Running { pid, .. } => format!("RUNNING [PID: {}]", pid),
                            AppStatus::Stopped => "STOPPED".to_string(),
                            AppStatus::Crashed{error, ..} => format!("CRASHED: {}", error),
                            AppStatus::Starting => "STARTING...".to_string(),
                            AppStatus::Stopping => "STOPPING...".to_string(),
                        }}
                    </span>
                </div>
                
                <div>
                    {"TYPE: "}
                    {match app.metadata.runtime_type {
                        RuntimeType::WasmModule => "WASM MODULE",
                        RuntimeType::WasmComponent => "WASM P2",
                        RuntimeType::PythonScript => "PYTHON 🐍",
                    }}
                    {" "}
                    <span class="runtime-icon">
                        {app.metadata.runtime_selection.icon()}
                    </span>
                </div>
                
                <div>
                    {"UUID: "}{format!("{}", uuid.to_string().chars().take(8).collect::<String>())}
                </div>
                
                {if let Some(metrics) = metrics {
                    html! {
                        <>
                            <div class="controls-metric-row">
                                {format!("CPU: {:.1}ms", metrics.cpu_time_ms)}
                            </div>
                            <div class="controls-metric-row">
                                {format!("MEM: {:.1}MB", metrics.memory_bytes as f64 / 1024.0 / 1024.0)}
                            </div>
                            <div class="controls-metric-row">
                                {format!("RUNTIME: {}s", metrics.wall_time_ms / 1000)}
                            </div>
                        </>
                    }
                } else {
                    html! {}
                }}
                
                <div class="controls-metric-row">
                    {{
                        let files = app_ctx.app_files.get(&uuid);
                        let file_count = files.map(|f| f.len()).unwrap_or(0);
                        let total_size = files
                            .map(|f| f.iter().map(|file| file.size).sum::<u64>())
                            .unwrap_or(0) as f64 / 1024.0;
                        format!("FILES: {} ({:.1} KB)", file_count, total_size)
                    }}
                </div>
            </div>
        </div>
    }
}