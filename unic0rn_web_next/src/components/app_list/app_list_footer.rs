use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct AppListFooterProps {
    pub running_count: usize,
    pub total_count: usize,
    pub max_parallel: Option<usize>,
    pub group_name: Option<String>,
}

#[function_component(AppListFooter)]
pub fn app_list_footer(props: &AppListFooterProps) -> Html {
    let text = if let Some(group) = &props.group_name {
        if let Some(max) = props.max_parallel {
            format!("[{}: {}/{}, MAX: {}]", group, props.running_count, props.total_count, max)
        } else {
            format!("[{}: {}/{}]", group, props.running_count, props.total_count)
        }
    } else {
        format!("[RUNNING {}/{}]", props.running_count, props.total_count)
    };
    
    html! {
        <div class="app-list-footer">
            {text}
        </div>
    }
}