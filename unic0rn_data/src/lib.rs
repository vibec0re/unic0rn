use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

fn default_run_group() -> String {
    "~SYS".to_string()
}

// Simple metadata with regular Strings!
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppAbout {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub contact: String,
}

impl AppAbout {
    pub fn new(name: &str, version: &str, author: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            author: author.to_string(),
            description: description.to_string(),
            contact: String::new(),
        }
    }
}

// App manifest from WASI apps (extracted via UCRN_STAGE=manifest)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppManifest {
    pub name: String,
    pub author: String,
    pub contact: String,
    pub version: String,
    pub description: String,
}

impl From<AppManifest> for AppAbout {
    fn from(manifest: AppManifest) -> Self {
        AppAbout {
            name: manifest.name,
            version: manifest.version,
            author: manifest.author,
            description: manifest.description,
            contact: manifest.contact,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RuntimeType {
    WasmModule,      // Direct WASM P1 module
    WasmComponent,   // WASI P2 Component
    PythonScript,    // Python via WASI Python runtime
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RuntimeSelection {
    Native,                         // Direct WASM execution
    Python { version: String },     // Python interpreter
    Ruby { version: String },       // Ruby interpreter  
    Node { version: String },       // Node.js runtime
    Auto,                           // Auto-detect (default)
}

impl Default for RuntimeSelection {
    fn default() -> Self {
        RuntimeSelection::Auto
    }
}

impl RuntimeSelection {
    pub fn display_name(&self) -> String {
        match self {
            RuntimeSelection::Native => "Native WASM".to_string(),
            RuntimeSelection::Python { version } => format!("Python {}", version),
            RuntimeSelection::Ruby { version } => format!("Ruby {}", version),
            RuntimeSelection::Node { version } => format!("Node.js {}", version),
            RuntimeSelection::Auto => "Auto-detect".to_string(),
        }
    }
    
    pub fn icon(&self) -> &str {
        match self {
            RuntimeSelection::Native => "⚡",
            RuntimeSelection::Python { .. } => "🐍",
            RuntimeSelection::Ruby { .. } => "💎",
            RuntimeSelection::Node { .. } => "🟢",
            RuntimeSelection::Auto => "🤖",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppMetadata {
    pub uuid: Uuid,
    pub about: AppAbout,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub runtime: RuntimeConfig,
    pub runtime_type: RuntimeType,
    #[serde(default)]
    pub runtime_selection: RuntimeSelection, // NEW: User-selectable runtime
    pub script_name: Option<String>, // For Python apps
    #[serde(default = "default_run_group")]
    pub run_group: String, // RunGroup assignment (default: ~SYS)
    #[serde(default)]
    pub options: AppOptions, // App execution options (restart policy, etc)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RuntimeConfig {
    pub memory_limit: String,
    pub timeout_seconds: u64,
    pub capabilities: Vec<String>,
    pub auto_restart: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppOptions {
    #[serde(default)]
    pub restart_policy: RestartPolicy,
    #[serde(default = "default_max_restarts")]
    pub max_restarts: u32,
    #[serde(default = "default_restart_delay_ms")]
    pub restart_delay_ms: u64,
    #[serde(default)]
    pub exponential_backoff: bool,
    #[serde(default = "default_max_backoff_ms")]
    pub max_backoff_ms: u64,
    #[serde(default)]
    pub restart_on_failure_only: bool,
    #[serde(default)]
    pub auto_restart: bool, // Auto-restart even on successful exit (return code 0)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RestartPolicy {
    Never,      // Never restart
    OnFailure,  // Restart only on crash
    Always,     // Always restart (even on success)
    Unless,     // Restart unless explicitly stopped
}

impl Default for RestartPolicy {
    fn default() -> Self {
        RestartPolicy::Never
    }
}

impl Default for AppOptions {
    fn default() -> Self {
        Self {
            restart_policy: RestartPolicy::Never,
            max_restarts: 10,  // Now means max rapid restarts in 5-second window
            restart_delay_ms: 1000,
            exponential_backoff: true,
            max_backoff_ms: 30000,
            restart_on_failure_only: true,
            auto_restart: false,
        }
    }
}

fn default_max_restarts() -> u32 { 10 }  // Max rapid restarts in 5s window
fn default_restart_delay_ms() -> u64 { 1000 }
fn default_max_backoff_ms() -> u64 { 30000 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AppStatus {
    Stopped,
    Starting,
    Running {
        pid: u32,
        started_at: DateTime<Utc>,
    },
    Stopping,
    Crashed {
        error: String,
        crashed_at: DateTime<Utc>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMessage {
    AppList(Vec<AppInfo>),
    AppStarted {
        uuid: Uuid,
        pid: u32,
    },
    AppStopped {
        uuid: Uuid,
        reason: StopReason,
    },
    StdioOutput {
        uuid: Uuid,
        output_type: OutputType,
        data: Vec<u8>,
    },
    AppAdded {
        uuid: Uuid,
    },
    AppUpdated {
        uuid: Uuid,
    },
    AppDeleted {
        uuid: Uuid,
    },
    MetadataUpdated {
        uuid: Uuid,
    },
    Error {
        code: ErrorCode,
        message: String,
    },
    ResourceMetrics {
        uuid: Uuid,
        metrics: ResourceStats,
    },
    // File operations
    FileList {
        uuid: Uuid,
        files: Vec<FileInfo>,
    },
    FileUploaded {
        uuid: Uuid,
        filename: String,
    },
    FileData {
        uuid: Uuid,
        filename: String,
        data: Vec<u8>,
    },
    FileDeleted {
        uuid: Uuid,
        filename: String,
    },
    DirCreated {
        uuid: Uuid,
        path: String,
    },
    DirDeleted {
        uuid: Uuid,
        path: String,
    },
    // TTY operations
    TTYAttached {
        uuid: Uuid,
    },
    TTYDetached {
        uuid: Uuid,
    },
    TTYOutput {
        uuid: Uuid,
        data: Vec<u8>,
    },
    TTYError {
        uuid: Uuid,
        message: String,
    },
    RunGroupList {
        groups: Vec<RunGroupInfo>,
    },
    AppKilledForGroup {
        killed_uuid: Uuid,
        started_uuid: Uuid,
        group: String,
    },
    // Runtime messages
    AvailableRuntimes {
        runtimes: Vec<RuntimeInfo>,
    },
    RuntimeUpdated {
        uuid: Uuid,
        runtime: RuntimeSelection,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeInfo {
    pub name: String,          // "python"
    pub display_name: String,  // "Python 3.13"
    pub icon: String,          // "🐍"
    pub version: String,       // "3.13"
    pub size_mb: u64,         // 28
    pub available: bool,       // Is it installed?
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunGroupInfo {
    pub name: String,
    pub max_parallel: Option<usize>,
    pub description: String,
    pub running_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
    pub modified: DateTime<Utc>,
    pub is_dir: bool,
    pub path: String,  // Full path including directories
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientMessage {
    ListApps,
    GetApp {
        uuid: Uuid,
    },
    StartApp {
        uuid: Uuid,
    },
    StopApp {
        uuid: Uuid,
    },
    RestartApp {
        uuid: Uuid,
    },
    AddApp {
        meta: AppMetadata,
        wasm: Vec<u8>,
    },
    AddPythonApp {
        script_name: String,
        script_content: Vec<u8>,
        run_group: Option<String>,  // Optional RunGroup assignment
    },
    UpdateApp {
        uuid: Uuid,
        wasm: Vec<u8>,
    },
    SetMetadata {
        uuid: Uuid,
        meta: AppMetadata,
    },
    DeleteApp {
        uuid: Uuid,
    },
    SetRunGroup {
        uuid: Uuid,
        group: String,
    },
    ListRunGroups,
    // Runtime management
    UpdateRuntime {
        uuid: Uuid,
        runtime: RuntimeSelection,
    },
    ListAvailableRuntimes,
    SubscribeToApp {
        uuid: Uuid,
    },
    UnsubscribeFromApp {
        uuid: Uuid,
    },
    // File operations
    ListFiles {
        uuid: Uuid,
        path: String,
    },
    UploadFile {
        uuid: Uuid,
        filename: String,
        data: Vec<u8>,
    },
    DownloadFile {
        uuid: Uuid,
        filename: String,
    },
    DeleteFile {
        uuid: Uuid,
        filename: String,
    },
    CreateDir {
        uuid: Uuid,
        path: String,
    },
    DeleteDir {
        uuid: Uuid,
        path: String,
    },
    ClearOutput {
        uuid: Uuid,
    },
    // TTY operations
    AttachTTY {
        uuid: Uuid,
    },
    DetachTTY {
        uuid: Uuid,
    },
    TTYInput {
        uuid: Uuid,
        data: Vec<u8>,
    },
    TTYResize {
        uuid: Uuid,
        cols: u16,
        rows: u16,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppInfo {
    pub metadata: AppMetadata,
    pub status: AppStatus,
    #[serde(default)]
    pub output_history: Vec<OutputLine>,
    #[serde(default)]
    pub restart_count: u32,  // Track how many times app has been restarted
    #[serde(default)]
    pub last_restart: Option<DateTime<Utc>>, // When was the last restart
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OutputLine {
    pub timestamp: DateTime<Utc>,
    pub output_type: OutputType,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OutputType {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StopReason {
    UserRequested,
    Timeout,
    Crashed(String),
    MemoryExceeded,
    NormalExit,  // App exited normally (return code 0)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ErrorCode {
    AppNotFound = 404,
    AppAlreadyRunning = 409,
    AppNotRunning = 410,
    InvalidWasm = 422,
    InternalError = 500,
    PermissionDenied = 403,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("App not found: {0}")]
    NotFound(Uuid),

    #[error("App already running: {0}")]
    AlreadyRunning(Uuid),

    #[error("App not running: {0}")]
    NotRunning(Uuid),

    #[error("Invalid WASM: {0}")]
    InvalidWasm(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_cbor::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceStats {
    pub memory_bytes: u64,
    pub memory_limit: u64,
    pub fuel_consumed: Option<u64>,
    pub fuel_remaining: Option<u64>,
    pub cpu_time_ms: u64,
    pub wall_time_ms: u64,
    pub instances: u32,
    pub tables: u32,
    pub memories: u32,
    pub timestamp: DateTime<Utc>,
}

impl AppMetadata {
    pub fn new(name: String, version: String, author: String, description: String) -> Self {
        let now = Utc::now();
        Self {
            uuid: Uuid::new_v4(),
            about: AppAbout {
                name,
                version,
                author,
                description,
                contact: String::new(),
            },
            created_at: now,
            updated_at: now,
            runtime: RuntimeConfig::default(),
            runtime_type: RuntimeType::WasmModule, // Default to WASM
            runtime_selection: RuntimeSelection::Auto, // Default to auto-detect
            script_name: None,
            run_group: "~SYS".to_string(), // Default to ~SYS (unlimited)
            options: AppOptions::default(),
        }
    }
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            memory_limit: "10MB".to_string(),
            timeout_seconds: 300,
            capabilities: vec!["stdio".to_string()],
            auto_restart: false,
        }
    }
}
