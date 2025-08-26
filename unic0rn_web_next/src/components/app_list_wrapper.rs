use yew::prelude::*;
use crate::contexts::use_app_context;

#[derive(Properties, PartialEq, Default)]
pub struct AppListProps {}

#[function_component(AppList)]
pub fn app_list(_props: &AppListProps) -> Html {
    let app_ctx = use_app_context();
    let apps = &app_ctx.apps;
    let selected_app = app_ctx.selected_app;
    
    html! {
        <div class="app-list-container">
            <div class="app-list-header">
                <div class="app-list-title">{"🦄 APPS"}</div>
            </div>
            <div class="app-list-content">
                {for apps.iter().map(|app| {
                    let uuid = app.metadata.uuid;
                    let selected = selected_app == Some(uuid);
                    let ctx = app_ctx.clone();
                    html! {
                        <div 
                            class={classes!("app-card", selected.then(|| "selected"))}
                            onclick={move |_| ctx.dispatch(crate::contexts::AppAction::SelectApp(Some(uuid)))}
                        >
                            <div class="app-card-body">
                                <div class="app-card-info">
                                    <div class={classes!("app-card-name", selected.then(|| "selected"))}>
                                        {&app.metadata.about.name}
                                    </div>
                                    <div class="app-card-author">{&app.metadata.about.author}</div>
                                </div>
                            </div>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}