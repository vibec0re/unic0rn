use yew::prelude::*;
use yew_router::prelude::*;
use crate::router::Route;
use crate::contexts::{use_app_context, use_websocket, use_rungroup_context, AppAction};
use crate::types::{AppStatus, ClientMessage};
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
    
    // Show ALL apps, but track which are in the active group
    let all_apps = app_ctx.apps.clone();
    
    // Count running apps in active group (or all if no group selected)
    let running_count = all_apps.iter()
        .filter(|a| {
            let in_group = if let Some(group) = &active_group {
                &a.metadata.run_group == group
            } else {
                true
            };
            in_group && matches!(a.status, AppStatus::Running{..})
        })
        .count();
    
    // Count total apps in active group
    let group_app_count = if let Some(group) = &active_group {
        all_apps.iter()
            .filter(|a| &a.metadata.run_group == group)
            .count()
    } else {
        all_apps.len()
    };
    
    html! {
        <div class="cyber-panel" style="width: 300px; display: flex; flex-direction: column; border-right: 1px solid var(--grid-lines);">
            <div style="padding: 0.5rem; border-bottom: 1px solid rgba(255, 0, 127, 0.2); background: linear-gradient(135deg, rgba(255, 0, 127, 0.12), rgba(157, 0, 255, 0.08));">
                <div style="color: var(--cyber-pink); font-weight: 600; text-align: center; padding: 2px; text-shadow: 0 0 3px var(--cyber-pink), 0 0 6px rgba(255, 0, 127, 0.4);">
                    {"◤ LAUNCHPAD ◥"}
                </div>
            </div>
            
            <div style="padding: 0.5rem;">
                // RunGroup buttons
                <div style="display: flex; gap: 0.25rem; margin-bottom: 1rem; margin-top: 0.5rem; flex-wrap: wrap;">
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
                                class={if is_active { "rungroup-btn active" } else { "rungroup-btn" }}
                                style="flex: 1;"
                            >
                                {format!("[{}]", group_name)}
                            </button>
                        }
                    })}
                </div>
                
                <button
                    onclick={on_toggle_upload}
                    class="cyber-btn w-100 mb-3 text-start"
                    style="padding: 0.5rem;"
                >
                    {"[+] NEW APP"}
                </button>
            </div>
            
            <div style="flex: 1; overflow-y: auto; padding: 0.5rem;">
                {for all_apps.iter().map(|app| {
                    let uuid = app.metadata.uuid;
                    let is_selected = app_ctx.selected_app == Some(uuid);
                    let _is_running = matches!(app.status, AppStatus::Running{..});
                    
                    // Check if this app is in the active group
                    let in_active_group = if let Some(group) = &active_group {
                        &app.metadata.run_group == group
                    } else {
                        true // If no group selected, all apps are "active"
                    };
                    
                    let status_color = match &app.status {
                        AppStatus::Running { .. } => "var(--matrix-green)",
                        AppStatus::Stopped => "var(--text-muted)",
                        AppStatus::Starting => "var(--warning-amber)",
                        AppStatus::Stopping => "var(--warning-amber)",
                        AppStatus::Crashed { .. } => "var(--error-red)",
                    };
                    
                    let status_icon = match &app.status {
                        AppStatus::Running { .. } => "◆",
                        AppStatus::Stopped => "◇",
                        AppStatus::Crashed { .. } => "⚠",
                        _ => "○",
                    };
                    
                    html! {
                        <div
                            style={format!(
                                "padding: 0.5rem; border: 1px solid {}; margin-bottom: 0.5rem; cursor: pointer; transition: all 0.2s; opacity: {};",
                                if in_active_group { "var(--grid-lines)" } else { "rgba(255, 255, 255, 0.05)" },
                                if in_active_group { "1" } else { "0.4" }
                            )}
                            class="hover:border-cyan-500"
                            onclick={on_select_app.reform(move |_| uuid)}
                        >
                            <div style="display: flex; align-items: center; gap: 0.5rem;">
                                <span style={format!("color: {};", status_color)}>{status_icon}</span>
                                <div style="flex: 1;">
                                    <div style={format!(
                                        "font-weight: 600; {}",
                                        if is_selected {
                                            "color: var(--cyber-cyan); text-shadow: 0 0 8px var(--cyber-cyan);"
                                        } else if !in_active_group {
                                            "color: var(--text-muted);"
                                        } else {
                                            ""
                                        }
                                    )}>
                                        {&app.metadata.about.name}
                                        {if matches!(app.metadata.runtime_type, crate::types::RuntimeType::PythonScript) {
                                            html! { <span style="color: #FFD700; margin-left: 0.5rem;">{"🐍"}</span> }
                                        } else {
                                            html! {}
                                        }}
                                    </div>
                                    <div style="font-size: 0.75rem; color: var(--text-muted);">
                                        {format!("by {}", &app.metadata.about.author)}
                                    </div>
                                </div>
                                <div style="font-size: 0.65rem; color: var(--text-muted); text-align: right;">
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
                                            <div style="color: var(--matrix-green); margin-top: 0.25rem; font-size: 0.6rem;">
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
            
            <div style="padding: 0.5rem; border-top: 1px solid var(--grid-lines); color: var(--text-muted); font-size: 0.875rem;">
                {if let Some(group) = &rungroup_ctx.selected_group {
                    if let Some(group_info) = rungroup_ctx.groups.iter().find(|g| &g.name == group) {
                        if let Some(max) = group_info.max_parallel {
                            format!("[{}: {}/{} RUNNING, MAX: {}]", group, running_count, group_app_count, max)
                        } else {
                            format!("[{}: {}/{} RUNNING]", group, running_count, group_app_count)
                        }
                    } else {
                        format!("[{}: {}/{} RUNNING]", group, running_count, group_app_count)
                    }
                } else {
                    format!("[ALL: {}/{} RUNNING]", running_count, all_apps.len())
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
