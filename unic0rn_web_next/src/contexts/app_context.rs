use yew::prelude::*;
use std::collections::HashMap;
use uuid::Uuid;
use unic0rn_data::{AppInfo, ResourceStats};

#[derive(Clone, Debug)]
pub struct AppState {
    pub apps: Vec<AppInfo>,
    pub selected_app: Option<Uuid>,
    pub terminal_outputs: HashMap<Uuid, Vec<String>>,
    pub metrics: HashMap<Uuid, ResourceStats>,
    pub app_files: HashMap<Uuid, Vec<unic0rn_data::FileInfo>>,
    pub file_viewer: Option<(String, Vec<u8>)>, // (filename, content)
    pub error_message: Option<String>,
    pub pending_download: Option<(Uuid, String)>, // Track file being downloaded
    pub show_upload_modal: bool, // Track upload modal visibility
}

impl PartialEq for AppState {
    fn eq(&self, _other: &Self) -> bool {
        // For now, always return false to force re-renders
        // TODO: Implement proper comparison once AppInfo has PartialEq
        false
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            apps: Vec::new(),
            selected_app: None,
            terminal_outputs: HashMap::new(),
            metrics: HashMap::new(),
            app_files: HashMap::new(),
            file_viewer: None,
            error_message: None,
            pending_download: None,
            show_upload_modal: false,
        }
    }
}

#[allow(dead_code)]
pub enum AppAction {
    SetApps(Vec<AppInfo>),
    AddApp(AppInfo),
    UpdateApp(AppInfo),
    UpdateAppStatus(Uuid, unic0rn_data::AppStatus),
    RemoveApp(Uuid),
    SelectApp(Option<Uuid>),
    AppendOutput(Uuid, String),
    ClearOutput(Uuid),
    UpdateMetrics(Uuid, ResourceStats),
    SetAppFiles(Uuid, Vec<unic0rn_data::FileInfo>),
    ShowFileViewer(String, Vec<u8>),
    CloseFileViewer,
    SetError(String),
    ClearError,
    SetPendingDownload(Uuid, String),
    ClearPendingDownload,
    ShowUploadModal,
    HideUploadModal,
}

impl Reducible for AppState {
    type Action = AppAction;

    fn reduce(self: std::rc::Rc<Self>, action: Self::Action) -> std::rc::Rc<Self> {
        let mut state = (*self).clone();
        
        match action {
            AppAction::SetApps(apps) => {
                // When setting apps from server, preserve any recent local status updates
                // This prevents race conditions where AppStopped updates get overwritten
                let mut updated_apps = apps;
                for app in &mut updated_apps {
                    // Check if we have a more recent local status for this app
                    if let Some(existing) = state.apps.iter().find(|a| a.metadata.uuid == app.metadata.uuid) {
                        // If the existing app is marked as Stopped or Crashed locally, preserve that
                        match &existing.status {
                            unic0rn_data::AppStatus::Stopped | unic0rn_data::AppStatus::Crashed { .. } => {
                                // Keep the local stopped/crashed status if server still thinks it's running
                                if matches!(app.status, unic0rn_data::AppStatus::Running { .. }) {
                                    gloo::console::log!("Preserving local stopped status for", app.metadata.uuid.to_string());
                                    app.status = existing.status.clone();
                                }
                            }
                            _ => {}
                        }
                    }
                }
                state.apps = updated_apps;
            }
            AppAction::AddApp(app) => {
                state.apps.push(app);
            }
            AppAction::UpdateApp(updated_app) => {
                if let Some(app) = state.apps.iter_mut().find(|a| a.metadata.uuid == updated_app.metadata.uuid) {
                    *app = updated_app;
                }
            }
            AppAction::UpdateAppStatus(uuid, status) => {
                gloo::console::log!("Updating app status for", uuid.to_string());
                if let Some(app) = state.apps.iter_mut().find(|a| a.metadata.uuid == uuid) {
                    gloo::console::log!("Found app, updating status");
                    app.status = status;
                } else {
                    gloo::console::error!("App not found for status update!", uuid.to_string());
                }
            }
            AppAction::RemoveApp(uuid) => {
                state.apps.retain(|a| a.metadata.uuid != uuid);
                state.terminal_outputs.remove(&uuid);
                state.metrics.remove(&uuid);
                state.app_files.remove(&uuid);
                if state.selected_app == Some(uuid) {
                    state.selected_app = None;
                }
            }
            AppAction::SelectApp(uuid) => {
                state.selected_app = uuid;
            }
            AppAction::AppendOutput(uuid, output) => {
                state.terminal_outputs.entry(uuid)
                    .or_insert_with(Vec::new)
                    .push(output);
            }
            AppAction::ClearOutput(uuid) => {
                state.terminal_outputs.remove(&uuid);
            }
            AppAction::UpdateMetrics(uuid, metrics) => {
                state.metrics.insert(uuid, metrics);
            }
            AppAction::SetAppFiles(uuid, files) => {
                state.app_files.insert(uuid, files);
            }
            AppAction::ShowFileViewer(filename, content) => {
                state.file_viewer = Some((filename, content));
            }
            AppAction::CloseFileViewer => {
                state.file_viewer = None;
            }
            AppAction::SetError(msg) => {
                state.error_message = Some(msg);
            }
            AppAction::ClearError => {
                state.error_message = None;
            }
            AppAction::SetPendingDownload(uuid, filename) => {
                state.pending_download = Some((uuid, filename));
            }
            AppAction::ClearPendingDownload => {
                state.pending_download = None;
            }
            AppAction::ShowUploadModal => {
                state.show_upload_modal = true;
            }
            AppAction::HideUploadModal => {
                state.show_upload_modal = false;
            }
        }
        
        state.into()
    }
}

pub type AppContext = UseReducerHandle<AppState>;

#[derive(Properties, PartialEq)]
pub struct AppContextProviderProps {
    pub children: Children,
}

#[function_component(AppContextProvider)]
pub fn app_context_provider(props: &AppContextProviderProps) -> Html {
    let state = use_reducer(AppState::default);

    html! {
        <ContextProvider<AppContext> context={state}>
            { props.children.clone() }
        </ContextProvider<AppContext>>
    }
}

#[hook]
pub fn use_app_context() -> AppContext {
    use_context::<AppContext>().expect("AppContext not found")
}