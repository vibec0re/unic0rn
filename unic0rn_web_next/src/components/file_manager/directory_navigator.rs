use yew::prelude::*;
use uuid::Uuid;

#[derive(Properties, Clone, PartialEq)]
pub struct DirectoryNavigatorProps {
    pub current_dir: String,
    pub app_uuid: Uuid,
    pub on_navigate_parent: Callback<()>,
    pub on_delete_dir: Callback<String>,
}

#[function_component(DirectoryNavigator)]
pub fn directory_navigator(props: &DirectoryNavigatorProps) -> Html {
    if props.current_dir == "/" {
        return html! {};
    }
    
    let on_delete = {
        let callback = props.on_delete_dir.clone();
        let dir = props.current_dir.clone();
        Callback::from(move |_| {
            if web_sys::window().unwrap()
                .confirm_with_message(&format!("D3L3T3 CURR3NT D1R3CT0RY {}?", &dir))
                .unwrap_or(false) 
            {
                callback.emit(dir.clone())
            }
        })
    };
    
    let on_parent = {
        let callback = props.on_navigate_parent.clone();
        Callback::from(move |_| callback.emit(()))
    };
    
    html! {
        <>
            <div class="file-entry">
                <button
                    onclick={on_delete}
                    class="file-entry-rmdir-btn hover:border-red-500 hover:text-red-400"
                >
                    {"[RMDIR THIS DIR]"}
                </button>
            </div>
            
            <div class="file-entry">
                <div 
                    class="file-entry-parent"
                    onclick={on_parent}
                >
                    <span class="file-entry-parent-label">
                        {"📁 [..]"}
                    </span>
                </div>
            </div>
        </>
    }
}