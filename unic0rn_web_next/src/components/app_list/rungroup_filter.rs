use yew::prelude::*;
use unic0rn_data::RunGroupInfo;

#[derive(Properties, Clone, Default)]
pub struct RunGroupFilterProps {
    #[prop_or_default]
    pub groups: Vec<RunGroupInfo>,
    #[prop_or_default]
    pub active_group: Option<String>,
    #[prop_or_default]
    pub on_select: Callback<Option<String>>,
}

impl PartialEq for RunGroupFilterProps {
    fn eq(&self, other: &Self) -> bool {
        self.groups.len() == other.groups.len() &&
        self.active_group == other.active_group
    }
}

#[function_component(RunGroupFilter)]
pub fn rungroup_filter(props: &RunGroupFilterProps) -> Html {
    html! {
        <div class="app-list-rungroups">
            {for props.groups.iter().map(|group| {
                let group_name = group.name.clone();
                let is_active = props.active_group.as_ref() == Some(&group_name);
                let group_for_click = group_name.clone();
                let on_select = props.on_select.clone();
                
                let onclick = Callback::from(move |_| {
                    on_select.emit(if is_active { None } else { Some(group_for_click.clone()) });
                });
                
                html! {
                    <button
                        onclick={onclick}
                        class={if is_active { 
                            "rungroup-btn active app-list-rungroup-btn" 
                        } else { 
                            "rungroup-btn app-list-rungroup-btn" 
                        }}
                    >
                        {format!("[{}]", group_name)}
                    </button>
                }
            })}
        </div>
    }
}