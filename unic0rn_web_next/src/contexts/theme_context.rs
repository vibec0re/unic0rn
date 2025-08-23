use yew::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeState {
    pub theme: ThemeMode,
    pub cyber_glow: bool,
    pub scanlines: bool,
    pub animations: bool,
}

#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub enum ThemeMode {
    V1b3c0r3,    // Default cyber theme
    Matrix,      // Green terminal
    Synthwave,   // Purple/pink
    Amber,       // Classic amber terminal
}

impl Default for ThemeState {
    fn default() -> Self {
        Self {
            theme: ThemeMode::V1b3c0r3,
            cyber_glow: true,
            scanlines: true,
            animations: true,
        }
    }
}

#[allow(dead_code)]
pub enum ThemeAction {
    SetTheme(ThemeMode),
    ToggleGlow,
    ToggleScanlines,
    ToggleAnimations,
}

impl Reducible for ThemeState {
    type Action = ThemeAction;

    fn reduce(self: std::rc::Rc<Self>, action: Self::Action) -> std::rc::Rc<Self> {
        let mut state = (*self).clone();
        
        match action {
            ThemeAction::SetTheme(theme) => {
                state.theme = theme;
            }
            ThemeAction::ToggleGlow => {
                state.cyber_glow = !state.cyber_glow;
            }
            ThemeAction::ToggleScanlines => {
                state.scanlines = !state.scanlines;
            }
            ThemeAction::ToggleAnimations => {
                state.animations = !state.animations;
            }
        }
        
        state.into()
    }
}

pub type ThemeContext = UseReducerHandle<ThemeState>;

#[derive(Properties, PartialEq)]
pub struct ThemeProviderProps {
    pub children: Children,
}

#[function_component(ThemeProvider)]
pub fn theme_provider(props: &ThemeProviderProps) -> Html {
    let state = use_reducer(ThemeState::default);

    html! {
        <ContextProvider<ThemeContext> context={state}>
            { props.children.clone() }
        </ContextProvider<ThemeContext>>
    }
}

#[hook]
pub fn use_theme() -> ThemeContext {
    use_context::<ThemeContext>().expect("ThemeContext not found")
}