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
        // Validate it's a WASI module
        Self::validate_wasi_module(&wasm)?;
        
        // Try to extract actual metadata from the WASI app
        match Self::extract_metadata_from_wasi(&wasm).await {
            Ok(about) => {
                // Use extracted metadata
                tracing::info!("🎉 Successfully extracted metadata: {:?}", about);
                metadata.about = about;
            },
            Err(e) => {
                // Keep user-provided metadata as fallback
                tracing::info!("Using user-provided metadata: {}", e);
            }
        }
        
        let uuid = metadata.uuid;
        let app_dir = self.app_dir(uuid);
        
        fs::create_dir_all(&app_dir).await?;
        
        let wasm_path = app_dir.join("app.wasm");
        fs::write(wasm_path, &wasm).await?;
        
        metadata.created_at = Utc::now();
        metadata.updated_at = metadata.created_at;
        
        // Save metadata as TOML for persistence (now with extracted metadata!)
        let meta_path = app_dir.join("app.meta.toml");
        let meta_content = toml::to_string_pretty(&metadata)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        fs::write(meta_path, meta_content).await?;
        
        let info = AppInfo {
            metadata,
            status: AppStatus::Stopped,
        };
        
        self.apps.insert(uuid, info);
        Ok(uuid)
    }
    
    fn validate_wasi_module(wasm: &[u8]) -> Result<(), AppError> {
        use wasmtime::{Engine, Module};
        
        let engine = Engine::default();
        let module = Module::new(&engine, wasm)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        
        // Check if it's a WASI binary (has WASI imports) OR a WASI library (has run_app export)
        let has_wasi_imports = module.imports().any(|import| import.module() == "wasi_snapshot_preview1");
        let has_run_app = module.exports().any(|export| export.name() == "run_app");
        
        if !has_wasi_imports && !has_run_app {
            return Err(AppError::InvalidWasm("Only WASI apps supported! Build as WASI binary (--target wasm32-wasip1) or WASI library (cdylib with run_app export)".to_string()));
        }
        
        // Prefer WASI libraries over binaries
        if has_run_app {
            tracing::info!("✨ Detected WASI Library with run_app export!");
        } else {
            tracing::info!("📦 Detected WASI Binary with WASI imports");
        }
        
        Ok(())
    }
    
    async fn extract_metadata_from_wasi(wasm: &[u8]) -> Result<unic0rn_data::AppAbout, AppError> {
        use wasmtime::{Engine, Module, Store, Linker, Config};
        use wasmtime_wasi::{WasiCtxBuilder, preview1::WasiP1Ctx};
        use wasmtime_wasi::preview1;
        use unic0rn_data::AppAbout;
        
        // Create engine with async support for WASI
        let mut config = Config::new();
        config.async_support(true);
        let engine = Engine::new(&config)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        
        let module = Module::new(&engine, wasm)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        
        // Build minimal WASI context with special env var for metadata extraction
        use wasmtime_wasi::pipe::MemoryOutputPipe;
        let stdout_pipe = MemoryOutputPipe::new(4096);  // Capture metadata output
        let wasi_ctx = WasiCtxBuilder::new()
            .stdout(stdout_pipe.clone())  // Capture stdout
            .stderr(MemoryOutputPipe::new(1024))  // Discard errors
            .env("UNIC0RN_EXTRACT_METADATA", "1")  // Signal metadata extraction mode
            .build_p1();
        
        // Create linker and add WASI imports
        let mut linker: Linker<WasiP1Ctx> = Linker::new(&engine);
        preview1::add_to_linker_async(&mut linker, |t| t)
            .map_err(|e| AppError::InvalidWasm(e.to_string()))?;
        
        // Create store and instantiate
        let mut store = Store::new(&engine, wasi_ctx);
        let instance = linker.instantiate_async(&mut store, &module).await
            .map_err(|e| AppError::InvalidWasm(format!("Failed to instantiate: {}", e)))?;
        
        // Try to call the exported get_app_about function - now returns AppBuffer!
        if let Ok(get_app_about) = instance.get_typed_func::<(), (i32, i32)>(&mut store, "get_app_about") {
            tracing::debug!("🎯 Found get_app_about function!");
            
            // Call the function to get AppBuffer (ptr, size)
            match get_app_about.call_async(&mut store, ()).await {
                Ok((ptr, size)) => {
                    tracing::debug!("get_app_about returned AppBuffer: ptr={}, size={}", ptr, size);
                    
                    // Get memory and read the CBOR data from AppBuffer
                    if let Some(memory) = instance.get_memory(&mut store, "memory") {
                        let data = memory.data(&store);
                        let ptr = ptr as usize;
                        let size = size as usize;
                        
                        if ptr + size <= data.len() {
                            let metadata_bytes = &data[ptr..ptr + size];
                            
                            // Deserialize CBOR from AppBuffer data
                            match serde_cbor::from_slice::<AppAbout>(metadata_bytes) {
                                Ok(about) => {
                                    tracing::info!("🎉 Successfully extracted metadata via AppBuffer: {:?}", about);
                                    return Ok(about);
                                }
                                Err(e) => {
                                    tracing::debug!("Failed to parse CBOR from AppBuffer: {}", e);
                                }
                            }
                        } else {
                            tracing::debug!("Invalid AppBuffer range: ptr={}, size={}, mem_size={}", ptr, size, data.len());
                        }
                    } else {
                        tracing::debug!("No memory export found");
                    }
                }
                Err(e) => {
                    tracing::debug!("Failed to call get_app_about: {}", e);
                }
            }
        } else {
            tracing::debug!("No get_app_about function found - using fallback");
        }
        
        // If extraction failed, return error
        Err(AppError::InvalidWasm("No get_app_about function exported (build as WASI library with cdylib)".to_string()))
    }

    pub async fn update_app(&self, uuid: Uuid, wasm: Vec<u8>) -> Result<(), AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }
        
        // Validate it's a WASI module
        Self::validate_wasi_module(&wasm)?;
        
        let app_dir = self.app_dir(uuid);
        let wasm_path = app_dir.join("app.wasm");
        fs::write(wasm_path, &wasm).await?;
        
        // Try to extract updated metadata
        if let Some(mut info) = self.apps.get_mut(&uuid) {
            // Try to extract actual metadata from the updated WASI app
            if let Ok(about) = Self::extract_metadata_from_wasi(&wasm).await {
                info.metadata.about = about;
            }
            info.metadata.updated_at = Utc::now();
            
            // Update the cached TOML
            let meta_path = app_dir.join("app.meta.toml");
            let meta_content = toml::to_string_pretty(&info.metadata)
                .map_err(|e| AppError::Internal(e.to_string()))?;
            fs::write(meta_path, meta_content).await?;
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