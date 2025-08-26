use yew::prelude::*;
use uuid::Uuid;

#[derive(Properties, Clone, PartialEq)]
pub struct DirectoryNavigatorProps {
    pub current_dir: String,
    pub app_uuid: Uuid,
    pub on_navigate: Callback<String>,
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
            let msg = format!(
                "⚠️ D4NG3R Z0N3! ⚠️\n\n🔥 D3L3T3 CURR3NT D1R3CT0RY?\n\n📁 {}\n\n💀 TH1S W1LL NUKE 3V3RYTH1NG! 💀\n\n⚡ N0 G01NG B4CK! ⚡", 
                &dir
            );
            if web_sys::window().unwrap()
                .confirm_with_message(&msg)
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
    
    // Generate breadcrumb navigation
    let breadcrumbs = {
        let parts: Vec<&str> = props.current_dir.split('/').filter(|s| !s.is_empty()).collect();
        let mut path = String::from("/");
        let mut crumbs = vec![(path.clone(), "/".to_string())];
        
        for part in parts {
            if !path.ends_with('/') {
                path.push('/');
            }
            path.push_str(part);
            crumbs.push((path.clone(), part.to_string()));
        }
        crumbs
    };
    
    html! {
        <>
            <div class="file-manager-breadcrumbs">
                {for breadcrumbs.iter().enumerate().map(|(i, (path, name))| {
                    let is_current = i == breadcrumbs.len() - 1;
                    if is_current {
                        html! {
                            <span class="breadcrumb-item current">{name}</span>
                        }
                    } else {
                        let path = path.clone();
                        let on_navigate = props.on_navigate.clone();
                        html! {
                            <>
                                <span 
                                    class="breadcrumb-item clickable"
                                    onclick={Callback::from(move |_| on_navigate.emit(path.clone()))}
                                >
                                    {name}
                                </span>
                                <span class="breadcrumb-separator">{" / "}</span>
                            </>
                        }
                    }
                })}
            </div>
            
            <div class="file-entry">
                <div 
                    class="file-entry-parent"
                    onclick={on_parent}
                >
                    <span class="file-entry-parent-label">
                        {"⬆️ .. (parent directory)"}
                    </span>
                </div>
            </div>
            
            {if props.current_dir != "/" {
                html! {
                    <div class="file-entry">
                        <button
                            onclick={on_delete}
                            class="file-entry-rmdir-btn cyber-btn danger"
                        >
                            {"🗑️ Delete Current Directory"}
                        </button>
                    </div>
                }
            } else {
                html! {}
            }}
        </>
    }
}