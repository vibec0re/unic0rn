use yew::prelude::*;
use web_sys::{WebSocket, MessageEvent, BinaryType, FileReader, DragEvent, File, HtmlInputElement};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use unic0rn_data::*;
use uuid::Uuid;

pub enum Msg {
    Connect,
    Disconnected,
    MessageReceived(ServerMessage),
    SendMessage(ClientMessage),
    RefreshApps,
    StartApp(Uuid),
    StopApp(Uuid),
    DeleteApp(Uuid),
    UpdateApp(Uuid),
    FileDropped(File),
    FileLoaded(Vec<u8>, String),
    ToggleUpload,
    ToggleUpdate(Uuid),
    // File management
    RefreshFiles(Uuid),
    UploadFileToApp(Uuid, File),
    FileUploadedToApp(Uuid, String, Vec<u8>),
    DownloadFile(Uuid, String),
    ShowFile(Uuid, String),
    DeleteStorageFile(Uuid, String),
    CloseFileViewer,
}

pub struct App {
    ws: Option<WebSocket>,
    connected: bool,
    apps: Vec<AppInfo>,
    terminal_outputs: std::collections::HashMap<Uuid, Vec<String>>,
    show_upload: bool,
    updating_app: Option<Uuid>,
    app_files: std::collections::HashMap<Uuid, Vec<unic0rn_data::FileInfo>>,
    viewing_file: Option<(Uuid, String, String)>, // (app_uuid, filename, content)
}

impl Component for App {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::Connect);
        
        Self {
            ws: None,
            connected: false,
            apps: vec![],
            terminal_outputs: std::collections::HashMap::new(),
            show_upload: false,
            updating_app: None,
            app_files: std::collections::HashMap::new(),
            viewing_file: None,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Connect => {
                let ws = WebSocket::new("ws://localhost:3030/ws").unwrap();
                ws.set_binary_type(BinaryType::Arraybuffer);
                
                let link = ctx.link().clone();
                let onmessage = Closure::wrap(Box::new(move |e: MessageEvent| {
                    if let Ok(array_buffer) = e.data().dyn_into::<js_sys::ArrayBuffer>() {
                        let array = js_sys::Uint8Array::new(&array_buffer);
                        let bytes = array.to_vec();
                        
                        if let Ok(msg) = serde_cbor::from_slice::<ServerMessage>(&bytes) {
                            link.send_message(Msg::MessageReceived(msg));
                        }
                    }
                }) as Box<dyn FnMut(MessageEvent)>);
                
                ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
                onmessage.forget();
                
                let link = ctx.link().clone();
                let onopen = Closure::wrap(Box::new(move |_| {
                    link.send_message(Msg::RefreshApps);
                }) as Box<dyn FnMut(JsValue)>);
                ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
                onopen.forget();
                
                let link = ctx.link().clone();
                let onerror = Closure::wrap(Box::new(move |_| {
                    link.send_message(Msg::Disconnected);
                }) as Box<dyn FnMut(JsValue)>);
                ws.set_onerror(Some(onerror.as_ref().unchecked_ref()));
                onerror.forget();
                
                self.ws = Some(ws);
                self.connected = true;
                true
            }
            
            Msg::Disconnected => {
                self.connected = false;
                self.ws = None;
                true
            }
            
            Msg::MessageReceived(msg) => {
                web_sys::console::log_1(&format!("🔍 WebUI received message: {:?}", msg).into());
                match msg {
                    ServerMessage::AppList(apps) => {
                        self.apps = apps.clone();
                        // Auto-refresh files for all apps
                        for app in &apps {
                            ctx.link().send_message(Msg::SendMessage(ClientMessage::ListFiles { 
                                uuid: app.metadata.uuid 
                            }));
                        }
                    }
                    ServerMessage::AppStarted { uuid, .. } => {
                        ctx.link().send_message(Msg::RefreshApps);
                        ctx.link().send_message(Msg::SendMessage(ClientMessage::SubscribeToApp { uuid }));
                        // Refresh files for the started app
                        ctx.link().send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                    }
                    ServerMessage::AppStopped { uuid, .. } => {
                        // Clear terminal output when app stops
                        self.terminal_outputs.remove(&uuid);
                        ctx.link().send_message(Msg::RefreshApps);
                        // Refresh files after app stops (may have created new files!)
                        ctx.link().send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                    }
                    ServerMessage::StdioOutput { uuid, output_type: _, data } => {
                        web_sys::console::log_1(&format!("🔍 WebUI received StdioOutput: {} bytes for {}", data.len(), uuid).into());
                        if let Ok(text) = String::from_utf8(data) {
                            web_sys::console::log_1(&format!("📺 Adding terminal output: {:?}", text).into());
                            let entry = self.terminal_outputs.entry(uuid).or_insert_with(Vec::new);
                            entry.push(text);
                            if entry.len() > 100 {
                                entry.drain(0..50);
                            }
                        }
                    }
                    ServerMessage::AppAdded { uuid } => {
                        ctx.link().send_message(Msg::RefreshApps);
                        self.show_upload = false;
                        // Refresh files for the new app
                        ctx.link().send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                        // Auto-start the uploaded app!
                        ctx.link().send_message(Msg::StartApp(uuid));
                    }
                    ServerMessage::Error { code: _, message } => {
                        // Show error in console and close upload dialog
                        web_sys::console::error_1(&format!("Upload error: {}", message).into());
                        self.show_upload = false;
                    }
                    ServerMessage::FileList { uuid, files } => {
                        self.app_files.insert(uuid, files);
                    }
                    ServerMessage::FileUploaded { uuid, filename: _ } => {
                        // Refresh file list
                        ctx.link().send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                    }
                    ServerMessage::FileData { uuid, filename, data } => {
                        // Check if this is for viewing or downloading
                        if let Some((view_uuid, view_filename, _)) = &self.viewing_file {
                            if view_uuid == &uuid && view_filename == &filename {
                                // Show file content
                                let content = String::from_utf8_lossy(&data).to_string();
                                self.viewing_file = Some((uuid, filename, content));
                                return true;
                            }
                        }
                        
                        // Otherwise trigger download
                        let blob = web_sys::Blob::new_with_u8_array_sequence(&js_sys::Array::of1(&js_sys::Uint8Array::from(&data[..]))).unwrap();
                        let url = web_sys::Url::create_object_url_with_blob(&blob).unwrap();
                        
                        let document = web_sys::window().unwrap().document().unwrap();
                        let a = document.create_element("a").unwrap();
                        a.set_attribute("href", &url).unwrap();
                        a.set_attribute("download", &filename).unwrap();
                        a.dyn_ref::<web_sys::HtmlElement>().unwrap().click();
                        
                        web_sys::Url::revoke_object_url(&url).unwrap();
                    }
                    ServerMessage::FileDeleted { uuid, filename: _ } => {
                        // Refresh file list
                        ctx.link().send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                    }
                    _ => {}
                }
                true
            }
            
            Msg::SendMessage(msg) => {
                if let Some(ref ws) = self.ws {
                    if let Ok(bytes) = serde_cbor::to_vec(&msg) {
                        let array = js_sys::Uint8Array::from(&bytes[..]);
                        let _ = ws.send_with_array_buffer(&array.buffer());
                    }
                }
                false
            }
            
            Msg::RefreshApps => {
                ctx.link().send_message(Msg::SendMessage(ClientMessage::ListApps));
                false
            }
            
            Msg::StartApp(uuid) => {
                // Clear terminal output before starting
                self.terminal_outputs.remove(&uuid);
                ctx.link().send_message(Msg::SendMessage(ClientMessage::StartApp { uuid }));
                ctx.link().send_message(Msg::SendMessage(ClientMessage::SubscribeToApp { uuid }));
                true
            }
            
            Msg::StopApp(uuid) => {
                ctx.link().send_message(Msg::SendMessage(ClientMessage::StopApp { uuid }));
                ctx.link().send_message(Msg::SendMessage(ClientMessage::UnsubscribeFromApp { uuid }));
                false
            }
            
            Msg::DeleteApp(uuid) => {
                ctx.link().send_message(Msg::SendMessage(ClientMessage::DeleteApp { uuid }));
                self.terminal_outputs.remove(&uuid);
                true
            }
            
            Msg::UpdateApp(uuid) => {
                self.updating_app = Some(uuid);
                self.show_upload = true;
                true
            }
            
            Msg::ToggleUpdate(uuid) => {
                if self.updating_app == Some(uuid) {
                    self.updating_app = None;
                } else {
                    self.updating_app = Some(uuid);
                    self.show_upload = true;
                }
                true
            }
            
            Msg::FileDropped(file) => {
                let file_name = file.name();
                let reader = FileReader::new().unwrap();
                
                let link = ctx.link().clone();
                let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                    let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                    if let Ok(result) = reader.result() {
                        if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                            let array = js_sys::Uint8Array::new(&array_buffer);
                            let bytes = array.to_vec();
                            link.send_message(Msg::FileLoaded(bytes, file_name.clone()));
                        }
                    }
                }) as Box<dyn FnMut(web_sys::Event)>);
                
                reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                reader.read_as_array_buffer(&file).unwrap();
                onload.forget();
                
                false
            }
            
            Msg::FileLoaded(wasm, name) => {
                if let Some(uuid) = self.updating_app {
                    ctx.link().send_message(Msg::SendMessage(ClientMessage::UpdateApp { uuid, wasm }));
                    self.updating_app = None;
                    self.show_upload = false;
                } else {
                    let meta = AppMetadata::new(
                        name.replace(".wasm", ""),
                        "1.0.0".to_string(),
                        "User".to_string(),
                        "Uploaded WASM app".to_string(),
                    );
                    ctx.link().send_message(Msg::SendMessage(ClientMessage::AddApp { meta, wasm }));
                }
                false
            }
            
            Msg::ToggleUpload => {
                self.show_upload = !self.show_upload;
                true
            }
            
            // File management
            Msg::RefreshFiles(uuid) => {
                ctx.link().send_message(Msg::SendMessage(ClientMessage::ListFiles { uuid }));
                false
            }
            
            Msg::ShowFile(uuid, filename) => {
                // Set viewing state and request file
                self.viewing_file = Some((uuid, filename.clone(), String::new()));
                ctx.link().send_message(Msg::SendMessage(ClientMessage::DownloadFile { uuid, filename }));
                true
            }
            
            Msg::CloseFileViewer => {
                self.viewing_file = None;
                true
            }
            
            Msg::UploadFileToApp(uuid, file) => {
                let file_name = file.name();
                let reader = FileReader::new().unwrap();
                
                let link = ctx.link().clone();
                let onload = Closure::wrap(Box::new(move |e: web_sys::Event| {
                    let reader = e.target().unwrap().dyn_into::<FileReader>().unwrap();
                    if let Ok(result) = reader.result() {
                        if let Ok(array_buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
                            let array = js_sys::Uint8Array::new(&array_buffer);
                            let bytes = array.to_vec();
                            link.send_message(Msg::FileUploadedToApp(uuid, file_name.clone(), bytes));
                        }
                    }
                }) as Box<dyn FnMut(web_sys::Event)>);
                
                reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                reader.read_as_array_buffer(&file).unwrap();
                onload.forget();
                
                false
            }
            
            Msg::FileUploadedToApp(uuid, filename, data) => {
                ctx.link().send_message(Msg::SendMessage(ClientMessage::UploadFile { 
                    uuid, 
                    filename, 
                    data 
                }));
                false
            }
            
            Msg::DownloadFile(uuid, filename) => {
                ctx.link().send_message(Msg::SendMessage(ClientMessage::DownloadFile { 
                    uuid, 
                    filename 
                }));
                false
            }
            
            Msg::DeleteStorageFile(uuid, filename) => {
                ctx.link().send_message(Msg::SendMessage(ClientMessage::DeleteFile { 
                    uuid, 
                    filename 
                }));
                false
            }
            
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        html! {
            <div class="min-h-screen bg-gray-900 text-gray-100">
                <nav class="bg-gray-800 border-b border-gray-700 px-6 py-4 flex justify-between items-center">
                    <h1 class="text-2xl font-bold text-cyan-400">{"🦄 Unic0rn WebRunner"}</h1>
                    <div class="flex gap-4 items-center">
                        <button 
                            onclick={ctx.link().callback(|_| Msg::RefreshApps)}
                            class="px-4 py-2 bg-gray-700 hover:bg-gray-600 rounded-lg transition"
                        >
                            {"🔄 Refresh"}
                        </button>
                        <button 
                            onclick={ctx.link().callback(|_| Msg::ToggleUpload)}
                            class="px-4 py-2 bg-cyan-600 hover:bg-cyan-700 rounded-lg transition"
                        >
                            {"📤 Upload WASM"}
                        </button>
                        <div class={if self.connected { "text-green-400" } else { "text-red-400" }}>
                            {if self.connected { "● Connected" } else { "● Disconnected" }}
                        </div>
                    </div>
                </nav>
                
                <main class="container mx-auto px-6 py-8">
                    {if self.show_upload {
                        self.render_upload(ctx)
                    } else {
                        html! {}
                    }}
                    
                    {if self.apps.is_empty() {
                        html! {
                            <div class="text-center py-12 text-gray-500">
                                {"No applications found. Upload a WASM app to get started!"}
                            </div>
                        }
                    } else {
                        html! {
                            <div class="grid gap-6">
                                {for self.apps.iter().map(|app| self.render_app(ctx, app))}
                            </div>
                        }
                    }}
                </main>
                
                {self.render_file_viewer(ctx)}
            </div>
        }
    }
}

impl App {
    fn render_app(&self, ctx: &Context<Self>, app: &AppInfo) -> Html {
        let uuid = app.metadata.uuid;
        let is_running = matches!(app.status, AppStatus::Running { .. });
        
        html! {
            <div class="bg-gray-800 rounded-lg border border-gray-700">
                <div class="p-6">
                    <div class="flex justify-between items-start mb-4">
                        <div>
                            <h3 class="text-xl font-semibold text-cyan-400">{&app.metadata.about.name}</h3>
                            <p class="text-gray-400 mt-1">{&app.metadata.about.description}</p>
                            <div class="flex gap-4 mt-2 text-sm text-gray-500">
                                <span>{format!("v{}", app.metadata.about.version)}</span>
                                <span>{format!("by {}", app.metadata.about.author)}</span>
                                // Size removed from AppInfo
                            </div>
                        </div>
                        
                        <div class="flex gap-2">
                            {if is_running {
                                let uuid_stop = uuid.clone();
                                html! {
                                    <button
                                        onclick={ctx.link().callback(move |_| Msg::StopApp(uuid_stop.clone()))}
                                        class="px-3 py-1 bg-red-600 hover:bg-red-700 rounded text-sm transition"
                                    >
                                        {"Stop"}
                                    </button>
                                }
                            } else {
                                html! {
                                    <>
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::StartApp(uuid.clone()))}
                                            class="px-3 py-1 bg-green-600 hover:bg-green-700 rounded text-sm transition"
                                        >
                                            {"Start"}
                                        </button>
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::UpdateApp(uuid.clone()))}
                                            class="px-3 py-1 bg-blue-600 hover:bg-blue-700 rounded text-sm transition"
                                        >
                                            {"Update"}
                                        </button>
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::DeleteApp(uuid.clone()))}
                                            class="px-3 py-1 bg-red-600 hover:bg-red-700 rounded text-sm transition"
                                        >
                                            {"Delete"}
                                        </button>
                                        <button
                                            onclick={ctx.link().callback(move |_| Msg::RefreshFiles(uuid.clone()))}
                                            class="px-3 py-1 bg-purple-600 hover:bg-purple-700 rounded text-sm transition"
                                        >
                                            {"Refresh Files"}
                                        </button>
                                    </>
                                }
                            }}
                        </div>
                    </div>
                    
                    <div class="flex items-center gap-2">
                        <span class="text-xs text-gray-500">{"Status:"}</span>
                        {self.render_status(&app.status)}
                    </div>
                </div>
                
                {if is_running || self.terminal_outputs.contains_key(&uuid) {
                    html! {
                        <div class="border-t border-gray-700">
                            {self.render_terminal(&uuid)}
                        </div>
                    }
                } else {
                    html! {}
                }}
                
                // Always show file manager
                <div class="border-t border-gray-700 p-4">
                    {self.render_file_manager(ctx, &uuid)}
                </div>
            </div>
        }
    }
    
    fn render_status(&self, status: &AppStatus) -> Html {
        let (text, color) = match status {
            AppStatus::Stopped => ("Stopped", "text-gray-500"),
            AppStatus::Starting => ("Starting...", "text-yellow-500"),
            AppStatus::Running { pid, .. } => {
                return html! {
                    <span class="text-green-500 text-xs">
                        {format!("Running (PID: {})", pid)}
                    </span>
                };
            },
            AppStatus::Stopping => ("Stopping...", "text-orange-500"),
            AppStatus::Crashed { error, .. } => {
                return html! {
                    <span class="text-red-500 text-xs" title={error.clone()}>
                        {"Crashed: "}{error}
                    </span>
                };
            },
        };
        
        html! {
            <span class={format!("text-xs {}", color)}>{text}</span>
        }
    }
    
    fn render_terminal(&self, uuid: &Uuid) -> Html {
        let output = self.terminal_outputs.get(uuid);
        
        html! {
            <div class="bg-black p-4 font-mono text-sm text-green-400 max-h-64 overflow-y-auto">
                {if let Some(lines) = output {
                    html! {
                        <div>
                            {for lines.iter().map(|line| html! {
                                <div class="whitespace-pre-wrap">{line}</div>
                            })}
                        </div>
                    }
                } else {
                    html! {
                        <div class="text-gray-600">{"Waiting for output..."}</div>
                    }
                }}
            </div>
        }
    }
    
    fn render_file_manager(&self, ctx: &Context<Self>, uuid: &Uuid) -> Html {
        let uuid = *uuid;
        let files = self.app_files.get(&uuid).cloned().unwrap_or_default();
        
        let onchange = ctx.link().callback(move |e: Event| {
            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
            if let Some(files) = input.files() {
                if let Some(file) = files.item(0) {
                    return Msg::UploadFileToApp(uuid, file);
                }
            }
            Msg::RefreshFiles(uuid)
        });
        
        html! {
            <div class="bg-gray-800 rounded p-4">
                <div class="flex justify-between items-center mb-4">
                    <h4 class="text-lg font-semibold text-cyan-400">{"📁 Storage Files"}</h4>
                    <label class="px-3 py-1 bg-green-600 hover:bg-green-700 rounded text-sm cursor-pointer transition">
                        {"Upload File"}
                        <input 
                            type="file"
                            class="hidden"
                            onchange={onchange}
                        />
                    </label>
                </div>
                
                {if files.is_empty() {
                    html! {
                        <p class="text-gray-500 text-center py-4">{"No files in storage"}</p>
                    }
                } else {
                    html! {
                        <div class="space-y-2">
                            {for files.iter().map(|file| {
                                let filename = file.name.clone();
                                let filename_dl = filename.clone();
                                let filename_del = filename.clone();
                                let size = format_file_size(file.size);
                                
                                html! {
                                    <div class="flex justify-between items-center bg-gray-700 rounded p-2">
                                        <div class="flex-1">
                                            <span class="text-sm">{&file.name}</span>
                                            <span class="text-xs text-gray-400 ml-2">{size}</span>
                                        </div>
                                        <div class="flex gap-2">
                                            <button
                                                onclick={ctx.link().callback(move |_| Msg::ShowFile(uuid, filename.clone()))}
                                                class="px-2 py-1 bg-green-600 hover:bg-green-700 rounded text-xs"
                                            >
                                                {"Show"}
                                            </button>
                                            <button
                                                onclick={ctx.link().callback(move |_| Msg::DownloadFile(uuid, filename_dl.clone()))}
                                                class="px-2 py-1 bg-blue-600 hover:bg-blue-700 rounded text-xs"
                                            >
                                                {"Download"}
                                            </button>
                                            <button
                                                onclick={ctx.link().callback(move |_| Msg::DeleteStorageFile(uuid, filename_del.clone()))}
                                                class="px-2 py-1 bg-red-600 hover:bg-red-700 rounded text-xs"
                                            >
                                                {"Delete"}
                                            </button>
                                        </div>
                                    </div>
                                }
                            })}
                        </div>
                    }
                }}
            </div>
        }
    }
    
    fn render_file_viewer(&self, ctx: &Context<Self>) -> Html {
        if let Some((_uuid, filename, content)) = &self.viewing_file {
            html! {
                <div class="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50 p-4">
                    <div class="bg-gray-800 rounded-lg max-w-4xl max-h-[90vh] w-full flex flex-col">
                        <div class="flex justify-between items-center p-4 border-b border-gray-700">
                            <h3 class="text-lg font-semibold text-cyan-400">
                                {format!("📄 {}", filename)}
                            </h3>
                            <button
                                onclick={ctx.link().callback(|_| Msg::CloseFileViewer)}
                                class="text-gray-400 hover:text-white text-2xl"
                            >
                                {"×"}
                            </button>
                        </div>
                        <div class="p-4 overflow-auto flex-1">
                            <pre class="font-mono text-sm text-gray-300 whitespace-pre-wrap">
                                {content}
                            </pre>
                        </div>
                    </div>
                </div>
            }
        } else {
            html! {}
        }
    }
    
    fn render_upload(&self, ctx: &Context<Self>) -> Html {
        let ondrop = ctx.link().callback(|e: DragEvent| {
            e.prevent_default();
            
            if let Some(files) = e.data_transfer().and_then(|dt| dt.files()) {
                if let Some(file) = files.item(0) {
                    return Msg::FileDropped(file);
                }
            }
            Msg::ToggleUpload
        });
        
        let ondragover = Callback::from(|e: DragEvent| {
            e.prevent_default();
        });
        
        let onchange = ctx.link().callback(|e: Event| {
            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
            if let Some(files) = input.files() {
                if let Some(file) = files.item(0) {
                    return Msg::FileDropped(file);
                }
            }
            Msg::ToggleUpload
        });
        
        html! {
            <div class="mb-8">
                <label for="file-upload" 
                    class="block p-8 bg-gray-800 rounded-lg border-2 border-dashed border-gray-600 text-center cursor-pointer hover:bg-gray-750 transition"
                    ondrop={ondrop}
                    ondragover={ondragover}
                >
                    <p class="text-xl mb-2">
                        {if self.updating_app.is_some() {
                            "🔄 Drop WASM file to update app"
                        } else {
                            "📦 Drop WASM file here"
                        }}
                    </p>
                    <p class="text-gray-400">
                        {if self.updating_app.is_some() {
                            "Updating existing app"
                        } else {
                            "or click to select file"
                        }}
                    </p>
                    <input 
                        id="file-upload"
                        type="file"
                        accept=".wasm"
                        class="hidden"
                        onchange={onchange}
                    />
                </label>
            </div>
        }
    }
}

fn format_file_size(size: u64) -> String {
    if size < 1024 {
        format!("{} B", size)
    } else if size < 1024 * 1024 {
        format!("{:.1} KB", size as f64 / 1024.0)
    } else {
        format!("{:.1} MB", size as f64 / (1024.0 * 1024.0))
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}