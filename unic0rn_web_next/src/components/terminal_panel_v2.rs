use yew::prelude::*;
use uuid::Uuid;
use crate::types::AppInfo;
use crate::contexts::{use_websocket, use_app_context};
use crate::types::ClientMessage;
use crate::components::terminal::{TerminalHeader, TerminalContainer, TerminalService};
use crate::components::canvas_overlay::CanvasOverlay;

#[derive(Properties, Clone)]
pub struct Props {
    pub app: Option<AppInfo>,
}

impl PartialEq for Props {
    fn eq(&self, other: &Self) -> bool {
        match (&self.app, &other.app) {
            (None, None) => true,
            (Some(a), Some(b)) => a.metadata.uuid == b.metadata.uuid,
            _ => false,
        }
    }
}

pub enum Msg {
    ClearTerminal,
    InitializeTerminal,
    AttachToApp(Uuid),
}

pub struct TerminalPanelV2 {
    initialized: bool,
}

impl Component for TerminalPanelV2 {
    type Message = Msg;
    type Properties = Props;

    fn create(_ctx: &Context<Self>) -> Self {
        gloo::console::log!("🚀 TerminalPanelV2::create");
        Self {
            initialized: false,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::ClearTerminal => {
                TerminalService::clear();
                true
            }
            Msg::InitializeTerminal => {
                if !self.initialized {
                    if let Ok(_) = TerminalService::initialize() {
                        self.initialized = true;
                        
                        // If we have an app, attach to it
                        if let Some(app) = &ctx.props().app {
                            ctx.link().send_message(Msg::AttachToApp(app.metadata.uuid));
                        }
                    }
                }
                true
            }
            Msg::AttachToApp(uuid) => {
                TerminalService::attach_to_app(uuid);
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let on_clear = ctx.link().callback(|_| Msg::ClearTerminal);
        
        let title = if let Some(app) = &ctx.props().app {
            format!("⟨ {} ⟩", app.metadata.about.name)
        } else {
            "⟨ NO APP SELECTED ⟩".to_string()
        };

        html! {
            <div class="cyber-panel terminal-panel-container">
                <TerminalHeader 
                    title={title}
                    on_clear={on_clear}
                />
                <div class="terminal-container">
                    <TerminalContainer id="terminal-container" />
                </div>
                <CanvasOverlay 
                    visible={false}
                    canvas_id={"int10h-canvas".to_string()}
                />
            </div>
        }
    }

    fn rendered(&mut self, ctx: &Context<Self>, first_render: bool) {
        if first_render {
            ctx.link().send_message(Msg::InitializeTerminal);
        }
    }

    fn changed(&mut self, ctx: &Context<Self>, old_props: &Self::Properties) -> bool {
        let new_app = &ctx.props().app;
        let old_app = &old_props.app;
        
        // Check if app changed
        let app_changed = match (old_app, new_app) {
            (None, Some(_)) => true,
            (Some(_), None) => true,
            (Some(old), Some(new)) => old.metadata.uuid != new.metadata.uuid,
            _ => false,
        };
        
        if app_changed {
            if let Some(app) = new_app {
                ctx.link().send_message(Msg::AttachToApp(app.metadata.uuid));
            }
        }
        
        true
    }
}

// Message handler hook for processing server messages
impl TerminalPanelV2 {
    pub fn handle_output(data: &[u8]) {
        TerminalService::write_output(data);
    }
}