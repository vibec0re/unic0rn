use yew::prelude::*;
use crate::contexts::{
    AppContextProvider,
    WebSocketProvider,
    RunGroupProvider,
    TerminalProvider,
    ThemeProvider,
};

#[derive(Properties, PartialEq)]
pub struct AppProvidersProps {
    pub children: Children,
}

#[function_component(AppProviders)]
pub fn app_providers(props: &AppProvidersProps) -> Html {
    html! {
        <ThemeProvider>
            <AppContextProvider>
                <RunGroupProvider>
                    <TerminalProvider>
                        <WebSocketProvider>
                            { props.children.clone() }
                        </WebSocketProvider>
                    </TerminalProvider>
                </RunGroupProvider>
            </AppContextProvider>
        </ThemeProvider>
    }
}