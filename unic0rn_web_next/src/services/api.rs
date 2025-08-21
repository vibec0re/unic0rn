use crate::types::{ClientMessage, ServerMessage};

pub struct ApiService;

impl ApiService {
    pub fn handle_server_message(msg: ServerMessage) {
        match msg {
            ServerMessage::AppList(apps) => {
                gloo::console::log!("Received app list:", apps.len());
            }
            ServerMessage::AppStarted { uuid, .. } => {
                gloo::console::log!("App started:", uuid.to_string());
            }
            ServerMessage::AppStopped { uuid, .. } => {
                gloo::console::log!("App stopped:", uuid.to_string());
            }
            ServerMessage::StdioOutput { uuid, data, .. } => {
                let output = String::from_utf8_lossy(&data);
                gloo::console::log!("App output from", uuid.to_string(), ":", output.as_ref());
            }
            _ => {}
        }
    }
    
    pub fn create_message(action: &str) -> Option<ClientMessage> {
        match action {
            "list" => Some(ClientMessage::ListApps),
            _ => None
        }
    }
}