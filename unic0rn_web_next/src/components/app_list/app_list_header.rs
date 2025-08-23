use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct AppListHeaderProps {
    pub on_new_app: Callback<()>,
}

#[function_component(AppListHeader)]
pub fn app_list_header(props: &AppListHeaderProps) -> Html {
    let onclick = {
        let callback = props.on_new_app.clone();
        Callback::from(move |_| callback.emit(()))
    };
    
    html! {
        <>
            <div class="app-list-header">
                <div class="app-list-title">
                    {"◤ LAUNCHPAD ◥"}
                </div>
            </div>
            <div class="app-list-controls">
                <button
                    onclick={onclick}
                    class="cyber-btn w-100 mb-3 text-start app-list-new-btn"
                >
                    {"[+] NEW APP"}
                </button>
            </div>
        </>
    }
}