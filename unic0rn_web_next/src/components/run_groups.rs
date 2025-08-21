use yew::prelude::*;
use wasm_bindgen::JsCast;
use crate::contexts::use_rungroup_context;

#[function_component(RunGroupButtons)]
pub fn run_group_buttons() -> Html {
    let rungroup_ctx = use_rungroup_context();
    
    let groups = vec![
        ("SYS", "System"),
        ("STAIRS", "Stairs"),
        ("DISPLAY", "Display"),
    ];
    
    html! {
        <div class="flex items-center gap-1">
            {
                groups.into_iter().map(|(key, name)| {
                    let is_active = rungroup_ctx.active_groups.get(name).copied().unwrap_or(false);
                    let ctx = rungroup_ctx.clone();
                    let name = name.to_string();
                    
                    let onclick = {
                        let name = name.clone();
                        Callback::from(move |_| {
                            ctx.dispatch(crate::contexts::rungroup_context::RunGroupAction::ToggleGroup(name.clone()));
                        })
                    };
                    
                    html! {
                        <button 
                            class={classes!(
                                "rungroup-btn",
                                is_active.then_some("active")
                            )}
                            {onclick}
                        >
                            {format!("[~{}]", key)}
                        </button>
                    }
                }).collect::<Html>()
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct RunGroupSelectorProps {
    pub on_select: Callback<Option<String>>,
}

#[function_component(RunGroupSelector)]
pub fn run_group_selector(props: &RunGroupSelectorProps) -> Html {
    let rungroup_ctx = use_rungroup_context();
    
    let onchange = {
        let on_select = props.on_select.clone();
        Callback::from(move |e: Event| {
            let target = e.target().unwrap();
            let select = target.dyn_into::<web_sys::HtmlSelectElement>().unwrap();
            let value = select.value();
            
            if value.is_empty() {
                on_select.emit(None);
            } else {
                on_select.emit(Some(value));
            }
        })
    };
    
    html! {
        <select 
            class="cyber-btn"
            value={rungroup_ctx.selected_group.clone().unwrap_or_default()}
            {onchange}
        >
            <option value="">{"All Groups"}</option>
            {
                rungroup_ctx.groups.iter().map(|group| {
                    html! {
                        <option value={group.name.clone()}>
                            {format!("{} ({}/{})", group.name, group.running_count, 
                                group.max_parallel.map(|m| m.to_string()).unwrap_or_else(|| "∞".to_string()))}
                        </option>
                    }
                }).collect::<Html>()
            }
        </select>
    }
}