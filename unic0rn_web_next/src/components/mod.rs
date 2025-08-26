pub mod common;
pub mod header;
pub mod status_bar;
pub mod nav_bar;
pub mod connection_status;
pub mod rungroup_status;
pub mod terminal_header;
pub mod app_control_buttons;
pub mod app_summary;
pub mod terminal_panel;
pub mod controls_panel;
pub mod upload_modal;
pub mod file_viewer;
pub mod error_modal;

// Old working components (needed for UI)
pub mod app_list_old;
pub mod file_manager_old;

// New modular components (incomplete)
pub mod terminal;
pub mod controls;
pub mod file_manager;  // Modular version
pub mod app_list;      // Modular version

// Temporary wrapper components
pub mod app_list_wrapper;
pub mod file_manager_wrapper;

pub use status_bar::StatusBar;
pub use nav_bar::NavBar;
pub use connection_status::ConnectionStatus;
pub use rungroup_status::RunGroupStatus;
pub use terminal_panel::TerminalPanel;
pub use controls_panel::ControlsPanel;
pub use upload_modal::UploadModal;
pub use file_viewer::FileViewer;
pub use error_modal::ErrorModal;
// TODO: Complete migration to modular components
// For now, use the OLD components that work
pub use app_list_old::AppList;
pub use file_manager_old::FileManager;

// Export new modular versions
