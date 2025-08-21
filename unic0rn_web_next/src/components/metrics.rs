use yew::prelude::*;
use crate::types::ResourceStats;

#[derive(Properties, Clone)]
pub struct MetricsDisplayProps {
    pub metrics: ResourceStats,
}

impl PartialEq for MetricsDisplayProps {
    fn eq(&self, other: &Self) -> bool {
        self.metrics.memory_bytes == other.metrics.memory_bytes &&
        self.metrics.cpu_time_ms == other.metrics.cpu_time_ms
    }
}

#[function_component(MetricsDisplay)]
pub fn metrics_display(props: &MetricsDisplayProps) -> Html {
    html! {
        <div class="cyber-panel p-2">
            <div class="grid grid-cols-2 gap-2 text-xs">
                <div class="metric-badge">
                    <span>{"CPU:"}</span>
                    <span>{format!("{}ms", props.metrics.cpu_time_ms)}</span>
                </div>
                <div class="metric-badge">
                    <span>{"MEM:"}</span>
                    <span>{format!("{:.1}MB", props.metrics.memory_bytes as f32 / 1024.0 / 1024.0)}</span>
                </div>
            </div>
        </div>
    }
}