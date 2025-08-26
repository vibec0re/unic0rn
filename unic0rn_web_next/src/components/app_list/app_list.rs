use yew::prelude::*;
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
    
    let apps = &app_ctx.apps;
    let selected_app = app_ctx.selected_app;
    let selected_group = &rungroup_ctx.selected_group;
    
    // Filter apps by selected run group
    let filtered_apps: Vec<&AppInfo> = if selected_group == "all" {
        apps.iter().collect()
    } else {
        apps.iter()
            .filter(|app| app.metadata.run_group == *selected_group)
            .collect()
    };
    
    let on_select = {
        let app_ctx = app_ctx.clone();
        Callback::from(move |uuid: uuid::Uuid| {
            app_ctx.dispatch(AppAction::SelectApp(Some(uuid)));
        })
    };
    
    let on_new_app = {
        let ws_ctx = ws_ctx.clone();
        Callback::from(move |_| {
            // Open upload modal or trigger new app flow
            gloo::console::log!("New app requested");
        })
    };
    
    html! {
        <div class="app-list-container">
            <AppListHeader 
                title={"🦄 APPS"} 
                on_new_app={on_new_app}
            />
            
            <div class="app-list-controls">
                <RunGroupFilter />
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
                                        selected={selected}
                                        on_click={on_select.clone()}
                                    />
                                }
                            })}
                        </>
                    }
                }}
            </div>
            
            <AppListFooter 
                total_apps={apps.len()}
                visible_apps={filtered_apps.len()}
                selected_group={selected_group.clone()}
            />
        </div>
    }
}