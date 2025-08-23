use yew::prelude::*;
use crate::contexts::{use_app_context, use_rungroup_context};

#[function_component(RunGroupStatus)]
pub fn rungroup_status() -> Html {
    let app_ctx = use_app_context();
    let rungroup_ctx = use_rungroup_context();
    
    if let Some(group_name) = &rungroup_ctx.selected_group {
        if let Some(group) = rungroup_ctx.groups.iter().find(|g| &g.name == group_name) {
            let apps_in_group = app_ctx.apps.iter()
                .filter(|a| &a.metadata.run_group == group_name)
                .count();
            let running_in_group = app_ctx.apps.iter()
                .filter(|a| &a.metadata.run_group == group_name && matches!(a.status, crate::types::AppStatus::Running{..}))
                .count();
            
            if let Some(max) = group.max_parallel {
                return html! {
                    <>
                        <span class="motto-vibec0re">
                            {format!("[RUNNING {}/{}, MAX: {}]", running_in_group, apps_in_group, max)}
                        </span>
                        <span class="motto-separator">{"│"}</span>
                    </>
                };
            }
        }
    }
    
    html! {}
}