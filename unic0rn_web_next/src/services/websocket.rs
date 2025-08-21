use web_sys::WebSocket;
use crate::types::{ClientMessage, ServerMessage};

pub struct WebSocketService {
    ws: Option<WebSocket>,
}

impl WebSocketService {
    pub fn new() -> Self {
        Self { ws: None }
    }
    
    pub fn connect(&mut self, url: &str) -> Result<(), String> {
        match WebSocket::new(url) {
            Ok(ws) => {
                self.ws = Some(ws);
                Ok(())
            }
            Err(_) => Err("Failed to connect".to_string())
        }
    }
    
    pub fn send(&self, msg: ClientMessage) -> Result<(), String> {
        if let Some(ws) = &self.ws {
            let data = serde_cbor::to_vec(&msg).map_err(|e| e.to_string())?;
            ws.send_with_u8_array(&data).map_err(|_| "Send failed".to_string())?;
            Ok(())
        } else {
            Err("Not connected".to_string())
        }
    }
    
    pub fn close(&mut self) {
        if let Some(ws) = &self.ws {
            let _ = ws.close();
            self.ws = None;
        }
    }
}