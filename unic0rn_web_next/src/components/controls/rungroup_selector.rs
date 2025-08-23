use yew::prelude::*;
use uuid::Uuid;
use wasm_bindgen::JsCast;

#[derive(Properties, Clone, PartialEq)]
pub struct RunGroupSelectorProps {
    pub uuid: Uuid,
    pub groups: Vec<String>,
    pub selected: String,
    pub on_change: Callback<String>,
}

#[function_component(RunGroupSelector)]
pub fn rungroup_selector(props: &RunGroupSelectorProps) -> Html {
    let onchange = {
        let callback = props.on_change.clone();
        Callback::from(move |e: Event| {
            if let Ok(select) = e.target().unwrap().dyn_into::<web_sys::HtmlSelectElement>() {
                callback.emit(select.value());
            }
        })
    };
    
    html! {
        <div class="controls-rungroup">
            <label class="controls-rungroup-label">
                {"RUNGROUP:"}
            </label>
            <select
                class="cyber-btn controls-rungroup-select"
                value={props.selected.clone()}
                onchange={onchange}
            >
                {for props.groups.iter().map(|group| {
                    let selected = &props.selected == group;
                    html! {
                        <option value={group.clone()} selected={selected}>
                            {group}
                        </option>
                    }
                })}
            </select>
        </div>
    }
}