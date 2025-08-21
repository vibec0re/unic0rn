use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Re-export from unic0rn_data
pub use unic0rn_data::{
    ClientMessage,
    ServerMessage,
    AppInfo,
    AppStatus,
    AppMetadata,
    AppAbout,
    RuntimeConfig,
    ResourceStats,
    FileInfo,
    RunGroupInfo,
    RuntimeType,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Notification {
    pub id: Uuid,
    pub message: String,
    pub level: NotificationLevel,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NotificationLevel {
    Info,
    Success,
    Warning,
    Error,
}