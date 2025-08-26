use crate::runner::WasmRunner;
use chrono::Utc;
use dashmap::DashMap;
use std::path::{Path, PathBuf, Component};
use std::sync::Arc;
use tokio::fs;
use unic0rn_data::{AppError, AppInfo, AppMetadata, AppStatus};
use uuid::Uuid;

pub struct Repository {
    base_path: PathBuf,
    apps: DashMap<Uuid, AppInfo>,
    runner: Arc<WasmRunner>,
}

impl Repository {
    /// Securely sanitize a path to prevent directory traversal attacks
    /// This ensures the path cannot escape the app's sandbox
    fn sanitize_path(path: &str) -> String {
        let path = Path::new(path.trim_start_matches('/'));
        
        // Use Path components to properly handle ../ and other traversal attempts
        let mut components = Vec::new();
        for component in path.components() {
            match component {
                Component::Normal(name) => {
                    // Only allow normal path components
                    if let Some(name_str) = name.to_str() {
                        // Additional check: no hidden files starting with .
                        if !name_str.starts_with('.') {
                            components.push(name_str);
                        }
                    }
                }
                // Ignore everything else (Parent, RootDir, CurDir, Prefix)
                _ => {}
            }
        }
        
        components.join("/")
    }
    
    pub async fn new<P: AsRef<Path>>(
        base_path: P,
        runner: Arc<WasmRunner>,
    ) -> anyhow::Result<Self> {
        let base_path = base_path.as_ref().to_path_buf();
        fs::create_dir_all(&base_path).await?;

        let repo = Self {
            base_path,
            apps: DashMap::new(),
            runner,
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

        let meta_content = fs::read_to_string(meta_path).await?;
        let metadata: AppMetadata = toml::from_str(&meta_content)?;

        // Only check for WASM file if it's not a Python app
        if !matches!(metadata.runtime_type, unic0rn_data::RuntimeType::PythonScript) {
            let wasm_path = app_dir.join("app.wasm");
            let wasm_metadata = fs::metadata(wasm_path).await?;
            let _size_bytes = wasm_metadata.len();
        }

        Ok(AppInfo {
            metadata,
            status: AppStatus::Stopped,
            output_history: Vec::new(),
            restart_count: 0,
            last_restart: None,
        })
    }

    pub async fn add_app(
        &self,
        mut metadata: AppMetadata,
        wasm: Vec<u8>,
    ) -> Result<Uuid, AppError> {
        // Validate it's a WASI module
        Self::validate_wasi_module(&wasm)?;
        
        // Auto-detect runtime for WASM (it's native!)
        metadata.runtime_selection = unic0rn_data::RuntimeSelection::Native;

        // Extract manifest from WASI app using UCRN_STAGE=manifest
        match self.runner.extract_manifest(&wasm).await {
            Ok(manifest) => {
                // Use extracted manifest!
                tracing::info!(
                    "🎉 Extracted manifest: name={}, author={}, contact={}",
                    manifest.name,
                    manifest.author,
                    manifest.contact
                );
                metadata.about = manifest.into(); // Convert AppManifest to AppAbout
            }
            Err(e) => {
                // Keep user-provided metadata as fallback
                tracing::warn!(
                    "Could not extract manifest, using user-provided metadata: {}",
                    e
                );
            }
        }

        let uuid = metadata.uuid;
        let app_dir = self.app_dir(uuid);

        fs::create_dir_all(&app_dir).await?;

        // Create storage directory for user files
        let storage_dir = app_dir.join("storage");
        fs::create_dir_all(&storage_dir).await?;
        tracing::debug!("📁 Created storage directory: {:?}", storage_dir);

        let wasm_path = app_dir.join("app.wasm");
        fs::write(wasm_path, &wasm).await?;

        metadata.created_at = Utc::now();
        metadata.updated_at = metadata.created_at;

        // Save metadata as TOML for persistence (now with extracted metadata!)
        let meta_path = app_dir.join("app.meta.toml");
        let meta_content =
            toml::to_string_pretty(&metadata).map_err(|e| AppError::Internal(e.to_string()))?;
        fs::write(meta_path, meta_content).await?;

        let info = AppInfo {
            metadata,
            status: AppStatus::Stopped,
            output_history: Vec::new(),
            restart_count: 0,
            last_restart: None,
        };

        self.apps.insert(uuid, info);
        Ok(uuid)
    }

    pub async fn add_python_app(
        &self,
        script_name: String,
        script_content: Vec<u8>,
    ) -> Result<Uuid, AppError> {
        self.add_python_app_with_group(script_name, script_content, None).await
    }
    
    pub async fn add_python_app_with_group(
        &self,
        script_name: String,
        script_content: Vec<u8>,
        run_group: Option<String>,
    ) -> Result<Uuid, AppError> {
        use unic0rn_data::RuntimeType;
        
        // Extract manifest from Python script using Python runtime
        tracing::debug!("🐍 Extracting manifest from Python script: {}", script_name);
        
        // Extract manifest - require proper decorator
        let (manifest, auto_restart) = self.runner.extract_python_manifest(&script_content).await
            .map_err(|e| {
                tracing::error!("❌ Python script missing @unic0rn.app decorator: {}", e);
                AppError::InvalidWasm(
                    "Python script must have @unic0rn.app decorator with manifest information".to_string()
                )
            })?;
        
        // Create metadata for Python app
        let mut metadata = AppMetadata::new(
            manifest.name.clone(),
            manifest.version.clone(),
            manifest.author.clone(),
            manifest.description.clone(),
        );
        
        metadata.runtime_type = RuntimeType::PythonScript;
        metadata.script_name = Some(script_name.clone());
        metadata.about.contact = manifest.contact;
        
        // Set auto_restart if specified in decorator
        if auto_restart {
            metadata.options.auto_restart = true;
        }
        
        // Set runtime selection for Python
        metadata.runtime_selection = unic0rn_data::RuntimeSelection::Python {
            version: "3.13".to_string(),
        };
        
        // Set RunGroup if provided
        if let Some(group) = run_group {
            metadata.run_group = group;
        }
        
        let uuid = metadata.uuid;
        let app_dir = self.app_dir(uuid);
        
        // Create app directory structure
        fs::create_dir_all(&app_dir).await?;
        
        // Create storage directory for Python script and data
        let storage_dir = app_dir.join("storage");
        fs::create_dir_all(&storage_dir).await?;
        tracing::debug!("📁 Created storage directory for Python app: {:?}", storage_dir);
        
        // Save Python script to storage
        let script_path = storage_dir.join(&script_name);
        fs::write(&script_path, &script_content).await?;
        tracing::debug!("📝 Saved Python script to: {:?}", script_path);
        
        // Create data directory for user files
        let data_dir = storage_dir.join("data");
        fs::create_dir_all(&data_dir).await?;
        
        // Save metadata
        metadata.created_at = Utc::now();
        metadata.updated_at = metadata.created_at;
        
        let meta_path = app_dir.join("app.meta.toml");
        let meta_content = toml::to_string_pretty(&metadata)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        fs::write(meta_path, meta_content).await?;
        
        // Create app info
        let info = AppInfo {
            metadata,
            status: AppStatus::Stopped,
            output_history: Vec::new(),
            restart_count: 0,
            last_restart: None,
        };
        
        self.apps.insert(uuid, info);
        tracing::info!("✅ Python app registered: {} ({})", manifest.name, uuid);
        
        Ok(uuid)
    }

    fn validate_wasi_module(wasm: &[u8]) -> Result<(), AppError> {
        use wasmtime::component::Component;
        use wasmtime::{Engine, Module};

        // Check if it's a Component (Preview 2) or Module (Preview 1)
        let is_component = wasm.len() >= 8 &&
            wasm[0] == 0x00 &&
            wasm[1] == 0x61 &&
            wasm[2] == 0x73 &&
            wasm[3] == 0x6D &&
            wasm[4] == 0x0d && // Component version
            wasm[5] == 0x00;

        let engine = Engine::default();

        if is_component {
            // Validate as Component
            Component::new(&engine, wasm)
                .map_err(|e| AppError::InvalidWasm(format!("Invalid WASI Component: {}", e)))?;
            tracing::debug!("✅ Valid WASI Preview 2 Component detected!");
        } else {
            // Validate as Module
            let module =
                Module::new(&engine, wasm).map_err(|e| AppError::InvalidWasm(e.to_string()))?;

            // Pure WASI Command applications only!
            let has_wasi_imports = module
                .imports()
                .any(|import| import.module() == "wasi_snapshot_preview1");
            let has_start = module.exports().any(|export| export.name() == "_start");

            if !has_wasi_imports || !has_start {
                return Err(AppError::InvalidWasm(
                    "Only pure WASI Command applications supported! Build with --target wasm32-wasip1".to_string()
                ));
            }
            tracing::debug!("✅ Valid WASI Preview 1 Module detected!");
        }

        Ok(())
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
            // Try to extract manifest from the updated WASI app
            if let Ok(manifest) = self.runner.extract_manifest(&wasm).await {
                tracing::debug!("🎉 Updated manifest from WASI app");
                info.metadata.about = manifest.into();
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

    pub async fn update_metadata(&self, uuid: Uuid, metadata: AppMetadata) -> Result<(), AppError> {
        if let Some(mut info) = self.apps.get_mut(&uuid) {
            // Update metadata fields while preserving UUID and timestamps
            info.metadata.about = metadata.about;
            info.metadata.run_group = metadata.run_group;  // Update RunGroup!
            info.metadata.options = metadata.options;  // Update options including auto_restart!
            info.metadata.updated_at = Utc::now();

            // Save updated metadata to disk
            let app_dir = self.app_dir(uuid);
            let meta_path = app_dir.join("app.meta.toml");
            let meta_content = toml::to_string_pretty(&info.metadata)
                .map_err(|e| AppError::Internal(e.to_string()))?;
            fs::write(meta_path, meta_content).await?;

            Ok(())
        } else {
            Err(AppError::NotFound(uuid))
        }
    }

    pub async fn get_app(&self, uuid: Uuid) -> Result<AppInfo, AppError> {
        self.apps
            .get(&uuid)
            .map(|entry| entry.clone())
            .ok_or(AppError::NotFound(uuid))
    }

    pub async fn list_apps(&self) -> Vec<AppInfo> {
        self.apps
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub async fn append_output(
        &self,
        uuid: Uuid,
        output_type: unic0rn_data::OutputType,
        data: Vec<u8>,
    ) {
        use chrono::Utc;
        use unic0rn_data::OutputLine;

        if let Some(mut app) = self.apps.get_mut(&uuid) {
            let output_line = OutputLine {
                timestamp: Utc::now(),
                output_type,
                data,
            };
            app.output_history.push(output_line);
        }
    }

    pub async fn clear_output_history(&self, uuid: Uuid) {
        if let Some(mut app) = self.apps.get_mut(&uuid) {
            app.output_history.clear();
        }
    }

    pub async fn delete_app(&self, uuid: Uuid) -> Result<(), AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }

        let app_dir = self.app_dir(uuid);
        if app_dir.exists() {
            fs::remove_dir_all(app_dir).await?;
        }
        self.apps.remove(&uuid);

        tracing::info!("🗑️ Deleted app {}", uuid);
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
        self.apps
            .get_mut(&uuid)
            .map(|mut entry| {
                entry.status = status;
            })
            .ok_or(AppError::NotFound(uuid))
    }
    
    pub async fn update_restart_info(&self, uuid: Uuid, restart_count: u32) {
        if let Some(mut entry) = self.apps.get_mut(&uuid) {
            entry.restart_count = restart_count;
            entry.last_restart = Some(Utc::now());
        }
    }

    fn app_dir(&self, uuid: Uuid) -> PathBuf {
        self.base_path.join(uuid.to_string())
    }

    pub fn storage_dir(&self, uuid: Uuid) -> PathBuf {
        self.app_dir(uuid).join("storage")
    }

    pub async fn list_files(&self, uuid: Uuid) -> Result<Vec<unic0rn_data::FileInfo>, AppError> {
        self.list_files_with_path(uuid, "/").await
    }
    
    pub async fn list_files_with_path(&self, uuid: Uuid, path: &str) -> Result<Vec<unic0rn_data::FileInfo>, AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }

        // Use secure path sanitization
        let clean_path = if path == "/" || path.is_empty() {
            String::new()
        } else {
            Self::sanitize_path(path)
        };
        
        tracing::debug!("📁 Listing files for path '{}' (clean: '{}')", path, clean_path);
        
        let storage_dir = self.storage_dir(uuid);
        let target_dir = if clean_path.is_empty() {
            storage_dir.clone()
        } else {
            storage_dir.join(&clean_path)
        };
        
        tracing::debug!("📁 Target directory: {:?}", target_dir);
        
        let mut files = Vec::new();

        if target_dir.exists() {
            let mut entries = fs::read_dir(&target_dir).await?;
            while let Some(entry) = entries.next_entry().await? {
                if let Ok(metadata) = entry.metadata().await {
                    let name = entry.file_name().to_string_lossy().to_string();
                    
                    // Build the full path relative to storage root
                    let full_path = if clean_path.is_empty() {
                        format!("/{}", name)
                    } else {
                        format!("/{}/{}", clean_path, name)
                    };
                    
                    if metadata.is_file() {
                        files.push(unic0rn_data::FileInfo {
                            name: name.clone(),
                            size: metadata.len(),
                            modified: Utc::now(), // Simplified for now
                            is_dir: false,
                            path: full_path,
                        });
                    } else if metadata.is_dir() {
                        files.push(unic0rn_data::FileInfo {
                            name: name.clone(),
                            size: 0,
                            modified: Utc::now(),
                            is_dir: true,
                            path: full_path,
                        });
                    }
                }
            }
            tracing::debug!("📁 Found {} entries in {:?}", files.len(), target_dir);
        } else {
            tracing::warn!("⚠️ Directory does not exist: {:?}", target_dir);
        }

        Ok(files)
    }

    pub async fn upload_file(
        &self,
        uuid: Uuid,
        filename: &str,
        data: &[u8],
    ) -> Result<(), AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }

        // Use secure path sanitization for the entire filename
        let safe_filename = Self::sanitize_path(filename);
        if safe_filename.is_empty() {
            return Err(AppError::Internal("Invalid filename".to_string()));
        }
        
        // Extract directory and filename from sanitized path
        let path_parts: Vec<&str> = safe_filename.split('/').collect();
        let (dir_path, file_name) = if path_parts.len() > 1 {
            let dirs = &path_parts[..path_parts.len()-1];
            (dirs.join("/"), path_parts[path_parts.len()-1].to_string())
        } else {
            (String::new(), safe_filename.clone())
        };
        
        // Sanitize filename
        let safe_filename = file_name
            .replace("..", "")
            .replace("/", "")
            .replace("\\", "");

        let storage_dir = self.storage_dir(uuid);
        let target_dir = if dir_path.is_empty() {
            storage_dir
        } else {
            let full_dir = storage_dir.join(&dir_path);
            // Create directory if it doesn't exist
            fs::create_dir_all(&full_dir).await?;
            full_dir
        };
        
        let file_path = target_dir.join(&safe_filename);
        fs::write(file_path, data).await?;

        Ok(())
    }

    pub async fn download_file(&self, uuid: Uuid, filename: &str) -> Result<Vec<u8>, AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }

        // Use secure path sanitization
        let safe_path = Self::sanitize_path(filename);
        if safe_path.is_empty() {
            return Err(AppError::Internal("Invalid filename".to_string()));
        }
        
        let file_path = self.storage_dir(uuid).join(&safe_path);

        let data = fs::read(file_path).await?;
        Ok(data)
    }

    pub async fn delete_file(&self, uuid: Uuid, filename: &str) -> Result<(), AppError> {
        if !self.apps.contains_key(&uuid) {
            return Err(AppError::NotFound(uuid));
        }

        // Use secure path sanitization
        let safe_path = Self::sanitize_path(filename);
        if safe_path.is_empty() {
            return Err(AppError::Internal("Invalid filename".to_string()));
        }
        
        let file_path = self.storage_dir(uuid).join(&safe_path);

        fs::remove_file(file_path).await?;
        Ok(())
    }

    pub async fn save_output(&self, uuid: Uuid, output: &str) -> Result<(), AppError> {
        let app_dir = self.app_dir(uuid);
        let output_path = app_dir.join("app.output");

        // Append to file instead of overwriting
        use tokio::io::AsyncWriteExt;
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(output_path)
            .await?;
        file.write_all(output.as_bytes()).await?;
        Ok(())
    }

    pub async fn clear_saved_output(&self, uuid: Uuid) -> Result<(), AppError> {
        let app_dir = self.app_dir(uuid);
        let output_path = app_dir.join("app.output");
        if output_path.exists() {
            fs::remove_file(output_path).await?;
        }
        Ok(())
    }

    pub async fn load_output(&self, uuid: Uuid) -> Result<Option<String>, AppError> {
        let app_dir = self.app_dir(uuid);
        let output_path = app_dir.join("app.output");

        if output_path.exists() {
            let output = fs::read_to_string(output_path).await?;
            Ok(Some(output))
        } else {
            Ok(None)
        }
    }
}
