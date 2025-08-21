// WebSocket configuration
pub const WS_URL: &str = "ws://localhost:3030/ws";
pub const RECONNECT_INTERVAL_MS: u32 = 3000;
pub const MAX_RECONNECT_ATTEMPTS: u32 = 10;

// Terminal configuration
pub const TERMINAL_COLS: u32 = 80;
pub const TERMINAL_ROWS: u32 = 24;

// UI configuration
pub const MAX_OUTPUT_LINES: usize = 1000;
pub const NOTIFICATION_TIMEOUT_MS: i32 = 5000;