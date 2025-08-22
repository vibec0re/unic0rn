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
        <div class="d-flex flex-column vh-100 bg-dark text-light overflow-hidden">
            // Top Bar - Bootstrap Navbar
            <nav class="navbar navbar-dark bg-black border-bottom border-secondary py-1">
                <div class="container-fluid">
                    <div class="d-flex align-items-center gap-3">
                        <span class="navbar-brand mb-0 h1 text-info fw-bold">
                            {"UNIC0RN_v4.2.0"}
                        </span>
                        <span class="badge bg-success">
                            {"▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓"}
                        </span>
                    </div>
                    <div class="d-flex align-items-center gap-3">
                        <span class="text-success small">
                            {"[SYSTEM::ONLINE]"}
                        </span>
                        <span class="small">
                            {if ws_ctx.connected { 
                                html! { <span class="text-info">{"[⚡CONNECTED]"}</span> }
                            } else { 
                                html! { <span class="text-warning">{"[⚠ DISCONNECTED]"}</span> }
                            }}
                        </span>
                    </div>
                </div>
            </nav>

            // Main Layout - Bootstrap Grid
            <div class="flex-grow-1 d-flex overflow-hidden">
                // Left Panel - App Matrix
                <AppList />
                
                // Center Panel - Terminal Output
                <TerminalPanel app={selected_app_for_terminal} />
                
                // Right Panel - Controls & Files
                <ControlsPanel app={selected_app_for_controls} />
            </div>

            // Bottom Bar - Bootstrap Footer
            <footer class="navbar navbar-dark bg-black border-top border-secondary py-1">
                <div class="container-fluid justify-content-center">
                    <div class="d-flex align-items-center gap-3" style="color: var(--matrix-green); font-weight: 500; font-size: 0.75rem;">
                        <span style="color: var(--cyber-cyan);">{"VIBEC0RE::ENGAGED"}</span>
                        <span class="text-danger">{"│"}</span>
                        <span style="color: var(--matrix-green);">{"SHIP > PLAN"}</span>
                        <span class="text-info">{"│"}</span>
                        <span style="color: var(--warning-amber);">{"CODE::CHEAP"}</span>
                        <span class="text-success">{"│"}</span>
                        <span style="color: var(--cyber-pink);">{"IDEAS::EXPENSIVE"}</span>
                        <span class="text-warning">{"│"}</span>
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
                        <span style="color: var(--matrix-green);">{"v4.2.0"}</span>
                    </div>
                </div>
            </footer>
            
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