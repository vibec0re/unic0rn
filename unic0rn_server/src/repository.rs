use std::path::{Path, PathBuf};
use std::collections::HashMap;
use tokio::fs;
use uuid::Uuid;
use dashmap::DashMap;
use unic0rn_data::{AppMetadata, AppInfo, AppStatus, AppError};
use chrono::Utc;

pub struct Repository {
    base_path: PathBuf,
    apps: DashMap<Uuid, AppInfo>,
}

impl Repository {
    pub async fn new<P: AsRef<Path>>(base_path: P) -> anyhow::Result<Self> {
        let base_path = base_path.as_ref().to_path_buf();
        fs::create_dir_all(&base_path).await?;
        
        let repo = Self {
            base_path,
            apps: DashMap::new(),
        };
        
        repo.scan_directory().await?;
        Ok(repo)
    }

    async fn scan_directory(&self) -> anyhow::Result<()> {
        let mut entries = fs::read_dir(&self.base_path).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            if entry.file_type().await?.is_dir() {
                if let Ok(uuid) = Uuid::parse_str(&entry.file_name().to_string_lossy()) {
                    if let Ok(info) = self.load_app_info(uuid).await {
                        self.apps.insert(uuid, info);
                    }
                }
            }
        }
        
        Ok(())
    }

    async fn load_app_info(&self, uuid: Uuid) -> anyhow::Result<AppInfo> {
        let app_dir = self.app_dir(uuid);
        let meta_path = app_dir.join("app.meta.toml");
        let wasm_path = app_dir.join("app.wasm");
        
        let meta_content = fs::read_to_string(meta_path).await?;
        let metadata: AppMetadata = toml::from_str(&meta_content)?;
        
        let wasm_metadata = fs::metadata(wasm_path).await?;
        let _size_bytes = wasm_metadata.len();
        
        Ok(AppInfo {
            metadata,
            status: AppStatus::Stopped,
        })
    }

    pub async fn add_app(&self, mut metadata: AppMetadata, wasm: Vec<u8>) -> Result<Uuid, AppError> {
        // Try to extract metadata from WASM if possible
        if let Ok(about) = Self::extract_metadata_from_wasm(&wasm) {
            // Use extracted about info
            metadata.about = about;
        }
        
        let uuid = metadata.uuid;
        let app_dir = self.app_dir(uuid);
        
        fs::create_dir_all(&app_dir).await?;
        
        let wasm_path = app_dir.join("app.wasm");
        fs::write(wasm_path, &wasm).await?;
        
        metadata.created_at = Utc::now();
        metadata.updated_at = metadata.created_at;
        
        // Still save metadata as TOML for persistence (but extracted from WASM!)
        let meta_path = app_dir.join("app.meta.toml");
        let meta_content = toml::to_string(&metadata)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        fs::write(meta_path, meta_content).await?;
        
        let info = AppInfo {
            metadata,
            status: AppStatus::Stopped,
        };
        
        self.apps.insert(uuid, info);
        Ok(uuid)
    }
    
    fn extract_metadata_from_wasm(wasm: &[u8]) -> Result<unic0rn_data::AppAbout, AppError> {
        use wasmtime::{Engine, Module, Store, Instance};
        use unic0rn_data::AppAbout;
        
        let engine = Engine::default();
        let module = Module::new(&engine, wasm)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        
        let mut store = Store::new(&engine, ());
        let instance = Instance::new(&mut store, &module, &[])
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        
        // Try new get_app_about function first (returns AppBuffer)
        if let Ok(get_app_about) = instance.get_typed_func::<(), (i32, i32)>(&mut store, "get_app_about") {
            if let Ok((ptr, len)) = get_app_about.call(&mut store, ()) {
                if let Some(memory) = instance.get_memory(&mut store, "memory") {
                    let data = memory.data(&store);
                    let ptr = ptr as usize;
                    let len = len as usize;
                    
                    if ptr + len <= data.len() {
                        let metadata_bytes = &data[ptr..ptr + len];
                        
                        // Deserialize CBOR
                        if let Ok(about) = serde_cbor::from_slice::<AppAbout>(metadata_bytes) {
                            return Ok(about);
                        }
                    }
                }
            }
        }
        
        // Fallback to legacy get_metadata/get_metadata_size functions
        if let Ok(get_metadata) = instance.get_typed_func::<(), i32>(&mut store, "get_metadata") {
            if let Ok(get_metadata_size) = instance.get_typed_func::<(), i32>(&mut store, "get_metadata_size") {
                if let Ok(metadata_ptr) = get_metadata.call(&mut store, ()) {
                    if let Ok(metadata_len) = get_metadata_size.call(&mut store, ()) {
                        if let Some(memory) = instance.get_memory(&mut store, "memory") {
                            let data = memory.data(&store);
                            let ptr = metadata_ptr as usize;
                            let len = metadata_len as usize;
                            
                            if ptr + len <= data.len() {
                                let metadata_bytes = &data[ptr..ptr + len];
                                
                                // Deserialize CBOR
                                if let Ok(about) = serde_cbor::from_slice::<AppAbout>(metadata_bytes) {
                                    return Ok(about);
                                }
                            }
                        }
                    }
                }
            }
        }
        
        // Fallback if no metadata export
        Ok(AppAbout::new(
            "Unknown App",
            "1.0.0",
            "Vibec0re",
            "WASM app"
        ))
    }

    pub async fn update_app(&self, uuid: Uuid, wasm: Vec<u8>) -> Result<(), AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }
        
        let wasm_path = self.app_dir(uuid).join("app.wasm");
        fs::write(wasm_path, &wasm).await?;
        
        if let Some(mut info) = self.apps.get_mut(&uuid) {
            info.metadata.updated_at = Utc::now();
        }
        
        Ok(())
    }

    pub async fn get_app(&self, uuid: Uuid) -> Result<AppInfo, AppError> {
        self.apps.get(&uuid)
            .map(|entry| entry.clone())
            .ok_or(AppError::NotFound(uuid))
    }

    pub async fn list_apps(&self) -> Vec<AppInfo> {
        self.apps.iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub async fn delete_app(&self, uuid: Uuid) -> Result<(), AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }
        
        let app_dir = self.app_dir(uuid);
        fs::remove_dir_all(app_dir).await?;
        self.apps.remove(&uuid);
        
        Ok(())
    }

    pub async fn get_wasm(&self, uuid: Uuid) -> Result<Vec<u8>, AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }
        
        let wasm_path = self.app_dir(uuid).join("app.wasm");
        Ok(fs::read(wasm_path).await?)
    }

    pub fn update_status(&self, uuid: Uuid, status: AppStatus) -> Result<(), AppError> {
        self.apps.get_mut(&uuid)
            .map(|mut entry| {
                entry.status = status;
            })
            .ok_or(AppError::NotFound(uuid))
    }

    fn app_dir(&self, uuid: Uuid) -> PathBuf {
        self.base_path.join(uuid.to_string())
    }
}