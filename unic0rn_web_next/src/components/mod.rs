pub mod common;
pub mod header;
pub mod sidebar;
pub mod terminal_old;
pub mod file_upload;
pub mod app_card;
pub mod metrics;
pub mod run_groups;
pub mod status_bar;
pub mod nav_bar;
pub mod connection_status;
pub mod rungroup_status;
pub mod terminal_header;
pub mod app_control_buttons;
pub mod app_summary;
pub mod app_list_old;
pub mod terminal_panel;
pub mod controls_panel;
pub mod upload_modal;
pub mod file_viewer;
pub mod error_modal;
pub mod file_manager_old;
pub mod canvas_overlay;

// New modular components
pub mod terminal;
pub mod controls;
pub mod file_manager;
pub mod app_list;
pub mod terminal_panel_v2;
pub mod file_manager_v2;

pub use header::Header;
pub use sidebar::Sidebar;
pub use terminal_old::Terminal;
pub use file_upload::FileUpload;
pub use app_card::AppCard;
pub use metrics::MetricsDisplay;
pub use run_groups::RunGroupSelector;
pub use status_bar::StatusBar;
pub use nav_bar::NavBar;
pub use connection_status::ConnectionStatus;
pub use rungroup_status::RunGroupStatus;
pub use terminal_header::TerminalHeader;
pub use app_control_buttons::AppControlButtons;
pub use app_summary::AppSummary;
pub use app_list_old::AppList;
pub use terminal_panel::TerminalPanel;
pub use controls_panel::ControlsPanel;
pub use upload_modal::UploadModal;
pub use file_viewer::FileViewer;
pub use error_modal::ErrorModal;
pub use file_manager_old::FileManager;
pub use canvas_overlay::CanvasOverlay;

// Export new modular versions
pub use terminal_panel_v2::TerminalPanelV2;
pub use file_manager_v2::FileManagerV2;