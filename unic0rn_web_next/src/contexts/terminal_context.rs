use yew::prelude::*;
use wasm_bindgen::prelude::*;
use std::collections::HashMap;
use uuid::Uuid;
use web_sys::HtmlElement;
use base64::Engine;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}

#[derive(Clone, Debug)]
pub struct TerminalInstance {
    pub element: Option<HtmlElement>,
    pub attached: bool,
    pub buffer: Vec<Vec<u8>>,
}

#[derive(Clone, Debug)]
pub struct TerminalState {
    pub terminals: HashMap<Uuid, TerminalInstance>,
    pub active_terminal: Option<Uuid>,
    pub attached_ttys: std::collections::HashSet<Uuid>,
    pub tty_outputs: HashMap<Uuid, Vec<Vec<u8>>>,
}

impl Default for TerminalState {
    fn default() -> Self {
        Self {
            terminals: HashMap::new(),
            active_terminal: None,
            attached_ttys: std::collections::HashSet::new(),
            tty_outputs: HashMap::new(),
        }
    }
}

impl PartialEq for TerminalState {
    fn eq(&self, other: &Self) -> bool {
        // Only re-render if terminal state actually changes
        self.attached_ttys == other.attached_ttys
            && self.active_terminal == other.active_terminal
            && self.terminals.len() == other.terminals.len()
    }
}

#[allow(dead_code)]
pub enum TerminalAction {
    CreateTerminal(Uuid),
    RemoveTerminal(Uuid),
    SetActiveTerminal(Option<Uuid>),
    AttachTerminal(Uuid, HtmlElement),
    DetachTerminal(Uuid),
    AppendOutput(Uuid, Vec<u8>),
    ClearBuffer(Uuid),
}

impl Reducible for TerminalState {
    type Action = TerminalAction;

    fn reduce(self: std::rc::Rc<Self>, action: Self::Action) -> std::rc::Rc<Self> {
        let mut state = (*self).clone();
        
        match action {
            TerminalAction::CreateTerminal(uuid) => {
                state.terminals.insert(uuid, TerminalInstance {
                    element: None,
                    attached: false,
                    buffer: Vec::new(),
                });
                state.attached_ttys.insert(uuid);
                state.tty_outputs.insert(uuid, Vec::new());
            }
            TerminalAction::RemoveTerminal(uuid) => {
                state.terminals.remove(&uuid);
                state.attached_ttys.remove(&uuid);
                state.tty_outputs.remove(&uuid);
                if state.active_terminal == Some(uuid) {
                    state.active_terminal = None;
                }
            }
            TerminalAction::SetActiveTerminal(uuid) => {
                state.active_terminal = uuid;
            }
            TerminalAction::AttachTerminal(uuid, element) => {
                if let Some(terminal) = state.terminals.get_mut(&uuid) {
                    terminal.element = Some(element);
                    terminal.attached = true;
                }
            }
            TerminalAction::DetachTerminal(uuid) => {
                gloo::console::log!(format!("🔌 Detaching terminal for {}", uuid));
                
                if let Some(terminal) = state.terminals.get_mut(&uuid) {
                    terminal.attached = false;
                }
                state.attached_ttys.remove(&uuid);
                
                // Keep the output buffer so we can show it when re-attached
                // But clear the terminal visually
                let clear_script = format!(r#"
                    if (window.terminals && window.terminals['{}']) {{
                        console.log('🧹 Clearing terminal for {}');
                        window.terminals['{}'].clear();
                    }}
                "#, uuid, uuid, uuid);
                
                let _ = eval(&clear_script);
            }
            TerminalAction::AppendOutput(uuid, data) => {
                gloo::console::log!(format!("📝 TerminalAction::AppendOutput for {}: {} bytes", uuid, data.len()));
                
                if let Some(terminal) = state.terminals.get_mut(&uuid) {
                    terminal.buffer.push(data.clone());
                }
                // Also append to TTY outputs if attached
                if state.attached_ttys.contains(&uuid) {
                    gloo::console::log!(format!("✅ App {} is attached, writing to terminal", uuid));
                    state.tty_outputs.entry(uuid)
                        .or_insert_with(Vec::new)
                        .push(data.clone());
                    
                    // Write to xterm.js terminal if it exists
                    let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
                    let write_script = format!(r#"
                        console.log('🖥️ Attempting to write {} bytes to terminal for app {}');
                        console.log('Current app UUID:', window.currentAppUuid);
                        console.log('Main terminal exists:', !!window.mainTerminal);
                        
                        if (window.mainTerminal && window.currentAppUuid === '{}') {{
                            const binaryString = atob('{}');
                            const bytes = new Uint8Array(binaryString.length);
                            for (let i = 0; i < binaryString.length; i++) {{
                                bytes[i] = binaryString.charCodeAt(i);
                            }}
                            window.mainTerminal.write(bytes);
                            console.log('✅ Wrote {} bytes to terminal');
                        }} else {{
                            console.log('⚠️ Terminal not attached to app {} (current: ' + window.currentAppUuid + ')');
                        }}
                    "#, data.len(), uuid, uuid, encoded, data.len(), uuid);
                    
                    let _ = eval(&write_script);
                } else {
                    gloo::console::log!(format!("❌ App {} not in attached_ttys!", uuid));
                }
            }
            TerminalAction::ClearBuffer(uuid) => {
                if let Some(terminal) = state.terminals.get_mut(&uuid) {
                    terminal.buffer.clear();
                }
            }
        }
        
        state.into()
    }
}

pub type TerminalContext = UseReducerHandle<TerminalState>;

#[derive(Properties, PartialEq)]
pub struct TerminalProviderProps {
    pub children: Children,
}

#[function_component(TerminalProvider)]
pub fn terminal_provider(props: &TerminalProviderProps) -> Html {
    let state = use_reducer(TerminalState::default);

    html! {
        <ContextProvider<TerminalContext> context={state}>
            { props.children.clone() }
        </ContextProvider<TerminalContext>>
    }
}

#[hook]
pub fn use_terminal_context() -> TerminalContext {
    use_context::<TerminalContext>().expect("TerminalContext not found")
}