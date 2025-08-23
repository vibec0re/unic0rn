use yew::prelude::*;
use unic0rn_data::{AppInfo, AppStatus};
use unic0rn_data::ResourceStats as AppMetrics;

#[derive(Properties, Clone)]
pub struct AppSummaryProps {
    pub app: AppInfo,
    pub metrics: Option<AppMetrics>,
    pub file_count: usize,
    pub total_file_size: u64,
}

impl PartialEq for AppSummaryProps {
    fn eq(&self, other: &Self) -> bool {
        self.app.metadata.uuid == other.app.metadata.uuid &&
        self.file_count == other.file_count &&
        self.total_file_size == other.total_file_size
    }
}

#[function_component(AppSummary)]
pub fn app_summary(props: &AppSummaryProps) -> Html {
    let status_text = match &props.app.status {
        AppStatus::Running { .. } => "RUNNING",
        AppStatus::Stopped => "STOPPED",
        AppStatus::Crashed { .. } => "CRASHED",
        _ => "UNKNOWN"
    };
    
    let is_running = matches!(props.app.status, AppStatus::Running{..});
    
    html! {
        <div class="controls-summary">
            <div class="controls-summary-title">
                {"[APP SUMMARY]"}
            </div>
            <div class="controls-summary-stats">
                <div class="controls-summary-status">
                    {format!("STATUS: {}", status_text)}
                </div>
                
                {if is_running {
                    if let Some(metrics) = &props.metrics {
                        let mem_mb = metrics.memory_bytes as f64 / 1_048_576.0;
                        let cpu_ms = metrics.cpu_time_ms;
                        let runtime_s = metrics.wall_time_ms / 1000;
                        let runtime_str = format_runtime(runtime_s);
                        
                        html! {
                            <>
                                <div class="controls-summary-metric">
                                    {format!("MEMORY: {:.1} MB", mem_mb)}
                                </div>
                                <div>
                                    {format!("CPU TIME: {} ms", cpu_ms)}
                                </div>
                                <div>
                                    {format!("RUNTIME: {}", runtime_str)}
                                </div>
                            </>
                        }
                    } else {
                        html! {}
                    }
                } else {
                    html! {}
                }}
                
                <div class="controls-summary-metric">
                    {format!("FILES: {} ({:.1} KB)", 
                        props.file_count, 
                        props.total_file_size as f64 / 1024.0
                    )}
                </div>
            </div>
        </div>
    }
}

fn format_runtime(runtime_s: u64) -> String {
    if runtime_s < 60 {
        format!("{}s", runtime_s)
    } else if runtime_s < 3600 {
        format!("{}m {}s", runtime_s / 60, runtime_s % 60)
    } else {
        format!("{}h {}m", runtime_s / 3600, (runtime_s % 3600) / 60)
    }
}