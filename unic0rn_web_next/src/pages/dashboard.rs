use yew::prelude::*;
use crate::contexts::{use_app_context, use_websocket, use_rungroup_context, AppAction};
use crate::components::{AppList, TerminalPanel, ControlsPanel, FileViewer, ErrorModal};

#[derive(Properties, PartialEq)]
pub struct DashboardProps {
    #[prop_or_default]
    pub app_id: Option<String>,
}

#[function_component(Dashboard)]
pub fn dashboard(props: &DashboardProps) -> Html {
    let app_ctx = use_app_context();
    let ws_ctx = use_websocket();
    let rungroup_ctx = use_rungroup_context();
    let _show_upload = use_state(|| false);
    
    // Select app from route if provided, or select first app if at root
    use_effect_with((props.app_id.clone(), app_ctx.apps.len(), rungroup_ctx.groups.len()), {
        let app_ctx = app_ctx.clone();
        let rungroup_ctx = rungroup_ctx.clone();
        let app_id = props.app_id.clone();
        move |_| {
            if let Some(id_str) = &app_id {
                // Route has an app ID - select it
                if let Ok(uuid) = id_str.parse::<uuid::Uuid>() {
                    // Only select if not already selected
                    if app_ctx.selected_app != Some(uuid) {
                        app_ctx.dispatch(AppAction::SelectApp(Some(uuid)));
                    }
                }
            } else if app_ctx.selected_app.is_none() && !app_ctx.apps.is_empty() && !rungroup_ctx.groups.is_empty() {
                // No app in route and no app selected - select first app in first group
                let first_group = &rungroup_ctx.groups[0].name;
                if let Some(first_app) = app_ctx.apps.iter()
                    .find(|a| a.metadata.run_group == *first_group) {
                    app_ctx.dispatch(AppAction::SelectApp(Some(first_app.metadata.uuid)));
                }
            }
        }
    });
    
    
    // Request apps list when connected
    use_effect_with(ws_ctx.connected, {
        let ws_ctx = ws_ctx.clone();
        move |connected| {
            if *connected {
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    crate::types::ClientMessage::ListApps
                ));
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    crate::types::ClientMessage::ListRunGroups
                ));
            }
            || {}
        }
    });
    
    // Request files when app is selected
    use_effect_with(app_ctx.selected_app, {
        let ws_ctx = ws_ctx.clone();
        move |selected| {
            if let Some(uuid) = selected {
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    crate::types::ClientMessage::ListFiles { uuid: *uuid }
                ));
            }
            || {}
        }
    });
    
    // Get fresh app data on every render
    let selected_app = app_ctx.selected_app
        .and_then(|uuid| app_ctx.apps.iter().find(|a| a.metadata.uuid == uuid));
    
    // Clone the app for passing to components (they need owned data)
    let selected_app_for_terminal = selected_app.cloned();
    let selected_app_for_controls = selected_app.cloned();
    
    html! {
        <div style="display: flex; flex-direction: column; height: 100vh; background: var(--void-black); color: var(--text-primary); overflow: hidden;">
            // Top Bar - EXACT replica
            <div style="height: 40px; background: var(--terminal-gray); border-bottom: 1px solid var(--grid-lines); display: flex; align-items: center; justify-content: space-between; padding: 0 1rem;">
                <div style="display: flex; align-items: center; gap: 1rem;">
                    <span class="neon-text" style="color: var(--cyber-cyan); font-weight: 800; font-size: 1.2rem;">
                        {"UNIC0RN_v4.2.0"}
                    </span>
                    <div style="background: var(--matrix-green); padding: 2px 8px; font-size: 0.75rem; color: black; font-weight: 600;">
                        {"▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓"}
                    </div>
                </div>
                <div style="display: flex; align-items: center; gap: 1rem;">
                    <span style="color: var(--matrix-green); font-size: 0.875rem;">
                        {"[SYSTEM::ONLINE]"}
                    </span>
                    <span style="color: var(--cyber-cyan); font-size: 0.875rem;">
                        {if ws_ctx.connected { "[⚡CONNECTED]" } else { "[⚠ DISCONNECTED]" }}
                    </span>
                </div>
            </div>

            // Main Layout - 3 panels
            <div style="flex: 1; display: flex; overflow: hidden;">
                // Left Panel - App Matrix
                <AppList />
                
                // Center Panel - Terminal Output
                <TerminalPanel app={selected_app_for_terminal} />
                
                // Right Panel - Controls & Files
                <ControlsPanel app={selected_app_for_controls} />
            </div>

            // Bottom Bar - EXACT from original
            <div style="height: 30px; background: var(--terminal-gray); border-top: 1px solid var(--grid-lines); display: flex; align-items: center; justify-content: center; gap: 2rem; font-size: 0.75rem; color: var(--text-muted);">
                <span>{"VIBEC0RE::ENGAGED"}</span>
                <span style="color: var(--cyber-pink);">{"│"}</span>
                <span>{"SHIP > PLAN"}</span>
                <span style="color: var(--cyber-cyan);">{"│"}</span>
                <span>{"CODE::CHEAP"}</span>
                <span style="color: var(--matrix-green);">{"│"}</span>
                <span>{"IDEAS::EXPENSIVE"}</span>
                <span style="color: var(--warning-amber);">{"│"}</span>
                {if let Some(group_name) = &rungroup_ctx.selected_group {
                    if let Some(group) = rungroup_ctx.groups.iter().find(|g| &g.name == group_name) {
                        let apps_in_group = app_ctx.apps.iter()
                            .filter(|a| &a.metadata.run_group == group_name)
                            .count();
                        let running_in_group = app_ctx.apps.iter()
                            .filter(|a| &a.metadata.run_group == group_name && matches!(a.status, crate::types::AppStatus::Running{..}))
                            .count();
                        
                        if let Some(max) = group.max_parallel {
                            html! {
                                <>
                                    <span style="color: var(--cyber-cyan);">
                                        {format!("[RUNNING {}/{}, MAX: {}]", running_in_group, apps_in_group, max)}
                                    </span>
                                    <span style="color: var(--warning-amber);">{"│"}</span>
                                </>
                            }
                        } else {
                            html! {}
                        }
                    } else {
                        html! {}
                    }
                } else {
                    html! {}
                }}
                <span>{"v4.2.0"}</span>
            </div>
            
            // File viewer modal
            {if let Some((filename, content)) = &app_ctx.file_viewer {
                let app_ctx_viewer = app_ctx.clone();
                html! {
                    <FileViewer
                        show={true}
                        filename={filename.clone()}
                        content={content.clone()}
                        on_close={Callback::from(move |_| {
                            app_ctx_viewer.dispatch(AppAction::CloseFileViewer);
                        })}
                    />
                }
            } else {
                html! {}
            }}
            
            // Error modal
            <ErrorModal
                error={app_ctx.error_message.clone()}
                on_dismiss={{
                    let app_ctx_error = app_ctx.clone();
                    Callback::from(move |_| {
                        app_ctx_error.dispatch(AppAction::ClearError);
                    })
                }}
            />
        </div>
    }
}