use yew::prelude::*;
use yew_router::prelude::*;
use crate::router::Route;
use crate::contexts::{use_app_context, use_websocket, use_rungroup_context, AppAction};
use unic0rn_data::{AppStatus, ClientMessage};
use crate::components::UploadModal;

#[function_component(AppList)]
pub fn app_list() -> Html {
    let app_ctx = use_app_context();
    let ws_ctx = use_websocket();
    let rungroup_ctx = use_rungroup_context();
    let navigator = use_navigator().unwrap();
    let show_upload = use_state(|| false);
    
    let on_toggle_upload = {
        let show_upload = show_upload.clone();
        Callback::from(move |_| show_upload.set(!*show_upload))
    };
    
    let on_close_upload = {
        let show_upload = show_upload.clone();
        Callback::from(move |_| show_upload.set(false))
    };
    
    let on_select_app = {
        let app_ctx = app_ctx.clone();
        let rungroup_ctx = rungroup_ctx.clone();
        let ws_ctx = ws_ctx.clone();
        let navigator = navigator.clone();
        Callback::from(move |uuid: uuid::Uuid| {
            app_ctx.dispatch(AppAction::SelectApp(Some(uuid)));
            // Clear manual RunGroup selection to let app's RunGroup take effect
            rungroup_ctx.dispatch(crate::contexts::rungroup_context::RunGroupAction::SelectGroup(None));
            // Auto-attach TTY like original
            ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                ClientMessage::AttachTTY { uuid }
            ));
            // Navigate to /app/{uuid}
            navigator.push(&Route::AppDetail { id: uuid.to_string() });
        })
    };
    
    // Auto-select RunGroup from selected app if no manual selection
    // This runs once when component mounts or when selected app changes
    {
        let rungroup_ctx_clone = rungroup_ctx.clone();
        let selected_app_uuid = app_ctx.selected_app;
        let apps = app_ctx.apps.clone();
        let selected_group = rungroup_ctx.selected_group.clone();
        
        use_effect_with((selected_app_uuid, apps.len(), selected_group), move |_| {
            // Only auto-select if no manual selection exists
            if rungroup_ctx_clone.selected_group.is_none() {
                if let Some(app_uuid) = selected_app_uuid {
                    // Find the app's RunGroup
                    if let Some(app) = apps.iter().find(|a| a.metadata.uuid == app_uuid) {
                        let app_group = app.metadata.run_group.clone();
                        gloo::console::log!(format!("Auto-selecting RunGroup: {}", app_group));
                        rungroup_ctx_clone.dispatch(crate::contexts::rungroup_context::RunGroupAction::SelectGroup(Some(app_group)));
                    }
                }
            }
        });
    }
    
    // Get the active group - use selected_group from context as truth
    let active_group = rungroup_ctx.selected_group.clone();
    
    let filtered_apps: Vec<_> = app_ctx.apps.iter()
        .filter(|app| {
            if let Some(group) = &active_group {
                &app.metadata.run_group == group
            } else {
                true // Show all if no group selected
            }
        })
        .cloned()
        .collect();
    
    // Count running apps in current view
    let running_count = filtered_apps.iter()
        .filter(|a| matches!(a.status, AppStatus::Running{..}))
        .count();
    
    html! {
        <div class="cyber-panel app-list-container">
            <div class="app-list-header">
                <div class="app-list-title">
                    {"◤ LAUNCHPAD ◥"}
                </div>
            </div>
            
            <div class="app-list-controls">
                // RunGroup buttons
                <div class="app-list-rungroups">
                    {for rungroup_ctx.groups.iter().map(|group| {
                        let group_name = group.name.clone();
                        // Check if this group is active (either manually selected or from selected app)
                        let is_active = active_group.as_ref() == Some(&group_name);
                        let is_manually_selected = rungroup_ctx.selected_group.as_ref() == Some(&group_name);
                        let group_for_click = group_name.clone();
                        let ctx = rungroup_ctx.clone();
                        
                        html! {
                            <button
                                onclick={Callback::from(move |_| {
                                    ctx.dispatch(crate::contexts::rungroup_context::RunGroupAction::SelectGroup(
                                        if is_manually_selected { None } else { Some(group_for_click.clone()) }
                                    ));
                                })}
                                class={if is_active { "rungroup-btn active app-list-rungroup-btn" } else { "rungroup-btn app-list-rungroup-btn" }}
                            >
                                {format!("[{}]", group_name)}
                            </button>
                        }
                    })}
                </div>
                
                <button
                    onclick={on_toggle_upload}
                    class="cyber-btn w-100 mb-3 text-start app-list-new-btn"
                >
                    {"[+] NEW APP"}
                </button>
            </div>
            
            <div class="app-list-content">
                {for filtered_apps.iter().map(|app| {
                    let uuid = app.metadata.uuid;
                    let is_selected = app_ctx.selected_app == Some(uuid);
                    let _is_running = matches!(app.status, AppStatus::Running{..});
                    
                    let status_icon = match &app.status {
                        AppStatus::Running { .. } => "◆",
                        AppStatus::Stopped => "◇",
                        AppStatus::Crashed { .. } => "⚠",
                        _ => "○",
                    };
                    
                    html! {
                        <div
                            class="app-card hover:border-cyan-500"
                            onclick={on_select_app.reform(move |_| uuid)}
                        >
                            <div class="app-card-body">
                                <span class={match &app.status {
                                    AppStatus::Running { .. } => "text-green",
                                    AppStatus::Stopped => "text-muted",
                                    AppStatus::Starting | AppStatus::Stopping => "text-amber",
                                    AppStatus::Crashed { .. } => "text-red",
                                }}>{status_icon}</span>
                                <div class="app-card-info">
                                    <div class={if is_selected { "app-card-name selected" } else { "app-card-name" }}>
                                        {&app.metadata.about.name}
                                        {if matches!(app.metadata.runtime_type, unic0rn_data::RuntimeType::PythonScript) {
                                            html! { <span class="app-card-python-icon">{"🐍"}</span> }
                                        } else {
                                            html! {}
                                        }}
                                    </div>
                                    <div class="app-card-author">
                                        {format!("by {}", &app.metadata.about.author)}
                                    </div>
                                </div>
                                <div class="app-card-status">
                                    {match &app.status {
                                        AppStatus::Running { .. } => "[RUNNING]",
                                        AppStatus::Stopped => "[STOPPED]",
                                        AppStatus::Crashed { .. } => "[CRASHED]",
                                        _ => "[UNKNOWN]",
                                    }}
                                    {if let Some(metrics) = app_ctx.metrics.get(&uuid) {
                                        let runtime_secs = metrics.wall_time_ms / 1000;
                                        let runtime_str = if runtime_secs < 60 {
                                            format!("{}s", runtime_secs)
                                        } else if runtime_secs < 3600 {
                                            format!("{}m{}s", runtime_secs / 60, runtime_secs % 60)
                                        } else {
                                            format!("{}h{}m", runtime_secs / 3600, (runtime_secs % 3600) / 60)
                                        };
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
                })}
            </div>
            
            <div class="app-list-footer">
                {if let Some(group) = &rungroup_ctx.selected_group {
                    if let Some(group_info) = rungroup_ctx.groups.iter().find(|g| &g.name == group) {
                        if let Some(max) = group_info.max_parallel {
                            format!("[RUNNING {}/{}, MAX: {}]", running_count, filtered_apps.len(), max)
                        } else {
                            format!("[RUNNING {}/{}]", running_count, filtered_apps.len())
                        }
                    } else {
                        format!("[RUNNING {}/{}]", running_count, filtered_apps.len())
                    }
                } else {
                    format!("[RUNNING {}/{}]", running_count, filtered_apps.len())
                }}
            </div>
            
            // Upload modal
            {if *show_upload {
                html! {
                    <UploadModal
                        show={true}
                        on_close={on_close_upload.clone()}
                        updating_app={None}
                    />
                }
            } else {
                html! {}
            }}
        </div>
    }
}
