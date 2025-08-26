use yew::prelude::*;
use yew_router::prelude::*;
use crate::router::Route;
use crate::contexts::{use_app_context, use_websocket, use_rungroup_context, AppAction};
use crate::components::{AppList, TerminalPanel, ControlsPanel, FileViewer, ErrorModal, NavBar, StatusBar, UploadModal};

#[derive(Properties, PartialEq)]
pub struct AppViewProps {
    #[prop_or_default]
    pub app_id: Option<String>,
}

#[function_component(AppView)]
pub fn app_view(props: &AppViewProps) -> Html {
    let app_ctx = use_app_context();
    let ws_ctx = use_websocket();
    let rungroup_ctx = use_rungroup_context();
    let navigator = use_navigator().unwrap();
    
    // Select app from route if provided, or navigate to first app if at root
    use_effect_with((props.app_id.clone(), app_ctx.apps.len(), rungroup_ctx.groups.len()), {
        let app_ctx = app_ctx.clone();
        let rungroup_ctx = rungroup_ctx.clone();
        let app_id = props.app_id.clone();
        let navigator = navigator.clone();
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
                // No app in route and no app selected - navigate to first app in first group
                let first_group = &rungroup_ctx.groups[0].name;
                if let Some(first_app) = app_ctx.apps.iter()
                    .find(|a| a.metadata.run_group == *first_group) {
                    // Navigate to the app - this will trigger selection via the route
                    navigator.push(&Route::AppDetail { id: first_app.metadata.uuid.to_string() });
                }
            }
        }
    });
    
    // Navigate to root if current app is deleted
    {
        let navigator = navigator.clone();
        let app_id = props.app_id.clone();
        use_effect_with((app_id.clone(), app_ctx.apps.clone()), move |(app_id, apps)| {
            if let Some(id_str) = app_id {
                if let Ok(uuid) = id_str.parse::<uuid::Uuid>() {
                    // Check if the app still exists
                    if !apps.iter().any(|a| a.metadata.uuid == uuid) {
                        // App was deleted - navigate to root
                        navigator.push(&Route::Dashboard);
                    }
                }
            }
            || {}
        });
    }
    
    // Request apps list when connected
    use_effect_with(ws_ctx.connected, {
        let ws_ctx = ws_ctx.clone();
        move |connected| {
            if *connected {
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    unic0rn_data::ClientMessage::ListApps
                ));
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    unic0rn_data::ClientMessage::ListRunGroups
                ));
            }
            || {}
        }
    });
    
    // Periodic refresh for running apps (every 5 seconds)
    {
        let ws_ctx = ws_ctx.clone();
        let app_ctx = app_ctx.clone();
        use_effect_with(ws_ctx.connected, move |connected| {
            let interval = if *connected {
                let ws_ctx = ws_ctx.clone();
                let app_ctx = app_ctx.clone();
                Some(gloo::timers::callback::Interval::new(2000, move || {
                    // Refresh more frequently when apps are in transitional states
                    let needs_refresh = app_ctx.apps.iter().any(|app| matches!(
                        app.status, 
                        unic0rn_data::AppStatus::Running { .. } |
                        unic0rn_data::AppStatus::Starting |
                        unic0rn_data::AppStatus::Stopping
                    ));
                    
                    // Also refresh if any app crashed recently (within last 10 seconds)
                    let has_recent_crash = app_ctx.apps.iter().any(|app| {
                        if let unic0rn_data::AppStatus::Crashed { crashed_at, .. } = &app.status {
                            let now = chrono::Utc::now();
                            let elapsed = now.signed_duration_since(*crashed_at);
                            elapsed.num_seconds() < 10
                        } else {
                            false
                        }
                    });
                    
                    if needs_refresh || has_recent_crash {
                        ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                            unic0rn_data::ClientMessage::ListApps
                        ));
                    }
                }))
            } else {
                None
            };
            
            // Return cleanup function that drops the interval
            move || drop(interval)
        });
    }
    
    // Request files when app is selected
    use_effect_with(app_ctx.selected_app, {
        let ws_ctx = ws_ctx.clone();
        move |selected| {
            if let Some(uuid) = selected {
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    unic0rn_data::ClientMessage::ListFiles { uuid: *uuid, path: "/".to_string() }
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
            <NavBar />

            // Main Layout - Bootstrap Grid
            <div class="flex-grow-1 d-flex overflow-hidden">
                // Left Panel - App Matrix
                <AppList />
                
                // Center Panel - Terminal Output
                <TerminalPanel app={selected_app_for_terminal} />
                
                // Right Panel - Controls & Files
                <ControlsPanel app={selected_app_for_controls} />
            </div>

            <StatusBar />
            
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
            
            // Upload modal
            <UploadModal
                show={app_ctx.show_upload_modal}
                on_close={{
                    let app_ctx_upload = app_ctx.clone();
                    Callback::from(move |_| {
                        app_ctx_upload.dispatch(AppAction::HideUploadModal);
                    })
                }}
                updating_app={None}
            />
            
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