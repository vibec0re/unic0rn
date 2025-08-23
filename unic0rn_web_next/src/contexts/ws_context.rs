use yew::prelude::*;
use web_sys::{WebSocket, BinaryType};
use wasm_bindgen::{JsCast, closure::Closure};
use crate::types::{ClientMessage, ServerMessage};

#[derive(Clone, Debug, PartialEq)]
pub struct WebSocketState {
    pub connected: bool,
    pub ws: Option<WebSocket>,
    pub error: Option<String>,
    pub reconnect_attempts: u32,
}

impl Default for WebSocketState {
    fn default() -> Self {
        Self {
            connected: false,
            ws: None,
            error: None,
            reconnect_attempts: 0,
        }
    }
}

#[allow(dead_code)]
pub enum WebSocketAction {
    Connect(String),
    Connected(WebSocket),
    Disconnect,
    Disconnected,
    SendMessage(ClientMessage),
    ReceiveMessage(ServerMessage),
    SetError(Option<String>),
    IncrementReconnect,
    ResetReconnect,
}

impl Reducible for WebSocketState {
    type Action = WebSocketAction;

    fn reduce(self: std::rc::Rc<Self>, action: Self::Action) -> std::rc::Rc<Self> {
        let mut state = (*self).clone();
        
        match action {
            WebSocketAction::Connect(_url) => {
                // Connection logic handled in provider
            }
            WebSocketAction::Connected(ws) => {
                state.ws = Some(ws);
                state.connected = true;
                state.error = None;
                state.reconnect_attempts = 0;
            }
            WebSocketAction::Disconnect => {
                if let Some(ws) = &state.ws {
                    let _ = ws.close();
                }
                state.ws = None;
                state.connected = false;
            }
            WebSocketAction::Disconnected => {
                state.connected = false;
                state.ws = None;
            }
            WebSocketAction::SendMessage(msg) => {
                if let Some(ws) = &state.ws {
                    if let Ok(data) = serde_cbor::to_vec(&msg) {
                        let _ = ws.send_with_u8_array(&data);
                    }
                }
            }
            WebSocketAction::ReceiveMessage(_msg) => {
                // Message handling done in provider
            }
            WebSocketAction::SetError(error) => {
                state.error = error;
            }
            WebSocketAction::IncrementReconnect => {
                state.reconnect_attempts += 1;
            }
            WebSocketAction::ResetReconnect => {
                state.reconnect_attempts = 0;
            }
        }
        
        state.into()
    }
}

pub type WebSocketContext = UseReducerHandle<WebSocketState>;

#[derive(Properties, PartialEq)]
pub struct WebSocketProviderProps {
    pub children: Children,
    #[prop_or("ws://localhost:3030/ws".to_string())]
    pub url: String,
}

#[function_component(WebSocketProvider)]
pub fn websocket_provider(props: &WebSocketProviderProps) -> Html {
    let state = use_reducer(WebSocketState::default);
    let url = props.url.clone();
    
    // Get other contexts to update them on messages
    let app_ctx = use_context::<crate::contexts::AppContext>();
    let terminal_ctx = use_context::<crate::contexts::TerminalContext>();
    let rungroup_ctx = use_context::<crate::contexts::RunGroupContext>();
    
    // Auto-connect on mount
    {
        let state = state.clone();
        let url = url.clone();
        let app_ctx_opt = app_ctx.clone();
        let terminal_ctx_opt = terminal_ctx.clone();
        let rungroup_ctx_opt = rungroup_ctx.clone();
        
        use_effect_with((), move |_| {
            gloo::console::log!("WebSocketProvider mounted, attempting connection...");
            if let (Some(app_ctx), Some(terminal_ctx), Some(rungroup_ctx)) = (app_ctx_opt.clone(), terminal_ctx_opt.clone(), rungroup_ctx_opt.clone()) {
                gloo::console::log!("All contexts available, connecting to:", &url);
                connect_websocket(&state, &url, app_ctx, terminal_ctx, rungroup_ctx);
            } else {
                gloo::console::error!("Missing contexts! Cannot connect WebSocket");
                gloo::console::error!("app_ctx:", app_ctx_opt.is_some());
                gloo::console::error!("terminal_ctx:", terminal_ctx_opt.is_some());
                gloo::console::error!("rungroup_ctx:", rungroup_ctx_opt.is_some());
            }
            || {}
        });
    }

    html! {
        <ContextProvider<WebSocketContext> context={state}>
            { props.children.clone() }
        </ContextProvider<WebSocketContext>>
    }
}

fn connect_websocket(
    state: &WebSocketContext, 
    url: &str,
    app_ctx: crate::contexts::AppContext,
    terminal_ctx: crate::contexts::TerminalContext,
    rungroup_ctx: crate::contexts::RunGroupContext,
) {
    if let Ok(ws) = WebSocket::new(url) {
        ws.set_binary_type(BinaryType::Arraybuffer);
        
        // Set up event handlers
        let state_clone = state.clone();
        let ws_clone = ws.clone();
        let onopen = Closure::wrap(Box::new(move |_| {
            gloo::console::log!("WebSocket connected!");
            state_clone.dispatch(WebSocketAction::Connected(ws_clone.clone()));
            
            // Send initial messages
            if let Ok(msg) = serde_cbor::to_vec(&ClientMessage::ListApps) {
                let _ = ws_clone.send_with_u8_array(&msg);
                gloo::console::log!("Sent ListApps");
            }
            if let Ok(msg) = serde_cbor::to_vec(&ClientMessage::ListRunGroups) {
                let _ = ws_clone.send_with_u8_array(&msg);
                gloo::console::log!("Sent ListRunGroups");
            }
        }) as Box<dyn FnMut(web_sys::Event)>);
        
        let state_clone = state.clone();
        let onclose = Closure::wrap(Box::new(move |e: web_sys::CloseEvent| {
            gloo::console::log!("WebSocket disconnected! Code:", e.code(), "Reason:", e.reason());
            state_clone.dispatch(WebSocketAction::Disconnected);
        }) as Box<dyn FnMut(web_sys::CloseEvent)>);
        
        let state_clone = state.clone();
        let onmessage = Closure::wrap(Box::new(move |e: web_sys::MessageEvent| {
            if let Ok(array_buffer) = e.data().dyn_into::<js_sys::ArrayBuffer>() {
                let array = js_sys::Uint8Array::new(&array_buffer);
                let bytes = array.to_vec();
                if let Ok(msg) = serde_cbor::from_slice::<ServerMessage>(&bytes) {
                    // Handle the message with context updates
                    crate::contexts::message_handler::handle_server_message(
                        msg.clone(),
                        &|action| app_ctx.dispatch(action),
                        &|action| terminal_ctx.dispatch(action),
                        &|action| rungroup_ctx.dispatch(action),
                        &|action| state_clone.dispatch(action),
                        &terminal_ctx.attached_ttys,
                        &app_ctx.pending_download,
                    );
                    
                    // Also dispatch to WebSocket state for any WS-specific handling
                    state_clone.dispatch(WebSocketAction::ReceiveMessage(msg));
                }
            }
        }) as Box<dyn FnMut(web_sys::MessageEvent)>);
        
        let state_clone = state.clone();
        let onerror = Closure::wrap(Box::new(move |_| {
            state_clone.dispatch(WebSocketAction::SetError(Some("WebSocket error".to_string())));
        }) as Box<dyn FnMut(web_sys::Event)>);
        
        ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
        ws.set_onclose(Some(onclose.as_ref().unchecked_ref()));
        ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        ws.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        
        // Keep closures alive
        onopen.forget();
        onclose.forget();
        onmessage.forget();
        onerror.forget();
    }
}

#[hook]
pub fn use_websocket() -> WebSocketContext {
    use_context::<WebSocketContext>().expect("WebSocketContext not found")
}