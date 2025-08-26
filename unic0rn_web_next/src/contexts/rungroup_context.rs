use yew::prelude::*;
use std::collections::HashMap;
use unic0rn_data::RunGroupInfo;

#[derive(Clone, Debug)]
pub struct RunGroupState {
    pub groups: Vec<RunGroupInfo>,
    pub selected_group: Option<String>,
    pub active_groups: HashMap<String, bool>,
}

impl PartialEq for RunGroupState {
    fn eq(&self, other: &Self) -> bool {
        self.selected_group == other.selected_group &&
        self.groups.len() == other.groups.len() &&
        self.active_groups == other.active_groups
    }
}

impl Default for RunGroupState {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            selected_group: None,
            active_groups: HashMap::new(),
        }
    }
}

#[allow(dead_code)]
pub enum RunGroupAction {
    SetGroups(Vec<RunGroupInfo>),
    SelectGroup(Option<String>),
    SetGroupActive(String, bool),
    ToggleGroup(String),
}

impl Reducible for RunGroupState {
    type Action = RunGroupAction;

    fn reduce(self: std::rc::Rc<Self>, action: Self::Action) -> std::rc::Rc<Self> {
        let mut state = (*self).clone();
        
        match action {
            RunGroupAction::SetGroups(groups) => {
                state.groups = groups;
                // Update active groups map
                for group in &state.groups {
                    state.active_groups.insert(group.name.clone(), false);
                }
                // Auto-select first group if none selected
                if state.selected_group.is_none() && !state.groups.is_empty() {
                    state.selected_group = Some(state.groups[0].name.clone());
                }
            }
            RunGroupAction::SelectGroup(group) => {
                state.selected_group = group;
            }
            RunGroupAction::SetGroupActive(name, active) => {
                state.active_groups.insert(name, active);
            }
            RunGroupAction::ToggleGroup(name) => {
                let current = state.active_groups.get(&name).copied().unwrap_or(false);
                state.active_groups.insert(name, !current);
            }
        }
        
        state.into()
    }
}

pub type RunGroupContext = UseReducerHandle<RunGroupState>;

#[derive(Properties, PartialEq)]
pub struct RunGroupProviderProps {
    pub children: Children,
}

#[function_component(RunGroupProvider)]
pub fn rungroup_provider(props: &RunGroupProviderProps) -> Html {
    let state = use_reducer(RunGroupState::default);

    html! {
        <ContextProvider<RunGroupContext> context={state}>
            { props.children.clone() }
        </ContextProvider<RunGroupContext>>
    }
}

#[hook]
pub fn use_rungroup_context() -> RunGroupContext {
    use_context::<RunGroupContext>().expect("RunGroupContext not found")
}