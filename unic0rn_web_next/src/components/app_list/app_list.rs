use yew::prelude::*;
use yew_router::prelude::*;
use crate::router::Route;
use crate::contexts::{use_app_context, use_rungroup_context, use_websocket, AppAction};
use unic0rn_data::{AppInfo, ClientMessage};
use super::{
    app_card_item::AppCardItem,
    rungroup_filter::RunGroupFilter,
    app_list_header::AppListHeader,
    app_list_footer::AppListFooter,
};

#[derive(Properties, PartialEq, Default)]
pub struct AppListProps {}

#[function_component(AppList)]
pub fn app_list(_props: &AppListProps) -> Html {
    let app_ctx = use_app_context();
    let rungroup_ctx = use_rungroup_context();
    let ws_ctx = use_websocket();
    let navigator = use_navigator().unwrap();
    
    // Request fresh app list on component mount
    {
        let ws_ctx = ws_ctx.clone();
        use_effect_with((), move |_| {
            if ws_ctx.connected {
                ws_ctx.dispatch(crate::contexts::ws_context::WebSocketAction::SendMessage(
                    ClientMessage::ListApps
                ));
            }
            || {}
        });
    }
    
    let apps = &app_ctx.apps;
    let selected_app = app_ctx.selected_app;
    let selected_group = &rungroup_ctx.selected_group;
    
    // Filter apps by selected run group
    let filtered_apps: Vec<&AppInfo> = if selected_group.as_deref() == Some("all") || selected_group.is_none() {
        apps.iter().collect()
    } else {
        apps.iter()
            .filter(|app| Some(app.metadata.run_group.clone()) == *selected_group)
            .collect()
    };
    
    let on_select = {
        let navigator = navigator.clone();
        Callback::from(move |uuid: uuid::Uuid| {
            // Navigate to the app's URL - this will trigger selection via the route
            navigator.push(&Route::AppDetail { id: uuid.to_string() });
        })
    };
    
    let on_new_app = {
        let app_ctx = app_ctx.clone();
        Callback::from(move |_| {
            app_ctx.dispatch(AppAction::ShowUploadModal);
        })
    };
    
    html! {
        <div class="app-list-container">
            <AppListHeader 
                on_new_app={on_new_app}
            />
            
            <div class="app-list-controls">
                <RunGroupFilter 
                    groups={rungroup_ctx.groups.clone()}
                    active_group={selected_group.clone()}
                    on_select={{
                        let rungroup_ctx = rungroup_ctx.clone();
                        Callback::from(move |group| {
                            rungroup_ctx.dispatch(crate::contexts::rungroup_context::RunGroupAction::SelectGroup(group));
                        })
                    }}
                />
            </div>
            
            <div class="app-list-content">
                {if filtered_apps.is_empty() {
                    html! {
                        <div class="app-list-empty">
                            <div class="empty-icon">{"📦"}</div>
                            <div class="empty-text">{"No apps yet"}</div>
                            <div class="empty-hint">{"Upload a WASM app to get started"}</div>
                        </div>
                    }
                } else {
                    html! {
                        <>
                            {for filtered_apps.iter().map(|app| {
                                let uuid = app.metadata.uuid;
                                let selected = selected_app == Some(uuid);
                                html! {
                                    <AppCardItem
                                        key={uuid.to_string()}
                                        app={(*app).clone()}
                                        is_selected={selected}
                                        on_select={on_select.clone()}
                                        metrics={app_ctx.metrics.get(&uuid).cloned()}
                                    />
                                }
                            })}
                        </>
                    }
                }}
            </div>
            
            <AppListFooter 
                total_count={filtered_apps.len()}
                running_count={filtered_apps.iter().filter(|app| matches!(app.status, unic0rn_data::AppStatus::Running { .. })).count()}
                max_parallel={selected_group.as_ref().and_then(|name| {
                    rungroup_ctx.groups.iter()
                        .find(|g| &g.name == name)
                        .and_then(|g| g.max_parallel)
                })}
                group_name={selected_group.clone()}
            />
        </div>
    }
}