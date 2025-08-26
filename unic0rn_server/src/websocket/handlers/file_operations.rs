use tracing::{debug, error, info};
use uuid::Uuid;

use crate::AppState;
use crate::websocket::session::WebSocketSession;
use unic0rn_data::{ErrorCode, ServerMessage};

pub async fn list_files(
    uuid: Uuid,
    path: Option<String>,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    let path_str = path.unwrap_or_else(|| "/".to_string());
    
    debug!("📁 Listing files for app {} at path: {}", uuid, path_str);
    
    // Use the repository's list_files_with_path which properly handles relative paths
    match state.repository.list_files_with_path(uuid, &path_str).await {
        Ok(files) => {
            debug!("📁 Found {} files/dirs at path {}", files.len(), path_str);
            Some(ServerMessage::FileList { uuid, files })
        }
        Err(e) => {
            error!("❌ Failed to list files: {}", e);
            Some(ServerMessage::Error {
                code: ErrorCode::AppNotFound,
                message: format!("Failed to list files: {}", e),
            })
        }
    }
}

pub async fn upload_file(
    uuid: Uuid,
    filename: String,
    content: Vec<u8>,
    _executable: bool,  // TODO: Handle executable flag in repository
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    match state.repository.upload_file(uuid, &filename, &content).await {
        Ok(_) => {
            info!("📤 Uploaded file: {} for app {}", filename, uuid);
            Some(ServerMessage::FileUploaded { uuid, filename })
        }
        Err(e) => {
            error!("❌ Failed to upload file: {}", e);
            Some(ServerMessage::Error {
                code: ErrorCode::InternalError,
                message: format!("Failed to upload file: {}", e),
            })
        }
    }
}

pub async fn download_file(
    uuid: Uuid,
    filename: String,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    match state.repository.download_file(uuid, &filename).await {
        Ok(content) => {
            debug!("📥 Downloaded file: {} for app {}", filename, uuid);
            Some(ServerMessage::FileData {
                uuid,
                filename,
                data: content,
            })
        }
        Err(e) => {
            error!("❌ Failed to download file: {}", e);
            Some(ServerMessage::Error {
                code: ErrorCode::AppNotFound,
                message: format!("Failed to download file: {}", e),
            })
        }
    }
}

pub async fn delete_file(
    uuid: Uuid,
    filename: String,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    match state.repository.delete_file(uuid, &filename).await {
        Ok(_) => {
            info!("🗑️ Deleted file: {} for app {}", filename, uuid);
            Some(ServerMessage::FileDeleted { uuid, filename })
        }
        Err(e) => {
            error!("❌ Failed to delete file: {}", e);
            Some(ServerMessage::Error {
                code: ErrorCode::InternalError,
                message: format!("Failed to delete file: {}", e),
            })
        }
    }
}

pub async fn create_dir(
    uuid: Uuid,
    path: String,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    // Path will be sanitized in repository, but do basic validation here
    if path.contains("..") || path.contains("//") {
        return Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: "Invalid directory path - no traversal allowed".to_string(),
        });
    }
    
    let storage_dir = state.repository.storage_dir(uuid);
    // Use std::path::Path for proper path handling
    let clean_path = std::path::Path::new(&path)
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/");
    
    let dir_path = storage_dir.join(&clean_path);
    
    // Double-check we're still within the storage directory
    if !dir_path.starts_with(&storage_dir) {
        return Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: "Invalid directory path".to_string(),
        });
    }
    
    match std::fs::create_dir_all(&dir_path) {
        Ok(_) => {
            info!("📁 Created directory: {} for app {}", clean_path, uuid);
            Some(ServerMessage::DirCreated { uuid, path: format!("/{}", clean_path) })
        }
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: e.to_string(),
        }),
    }
}

pub async fn delete_dir(
    uuid: Uuid,
    path: String,
    _session: &mut WebSocketSession,
    state: &AppState,
) -> Option<ServerMessage> {
    // Path will be sanitized in repository, but do basic validation here
    if path.contains("..") || path.contains("//") {
        return Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: "Invalid directory path - no traversal allowed".to_string(),
        });
    }
    
    let storage_dir = state.repository.storage_dir(uuid);
    // Use std::path::Path for proper path handling
    let clean_path = std::path::Path::new(&path)
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/");
    
    let dir_path = storage_dir.join(&clean_path);
    
    // Double-check we're still within the storage directory
    if !dir_path.starts_with(&storage_dir) {
        return Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: "Invalid directory path".to_string(),
        });
    }
    
    // Don't allow deleting the storage root itself
    if dir_path == storage_dir {
        return Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: "Cannot delete storage root".to_string(),
        });
    }
    
    match std::fs::remove_dir_all(&dir_path) {
        Ok(_) => {
            info!("🗑️ Deleted directory: {} for app {}", clean_path, uuid);
            Some(ServerMessage::DirDeleted { uuid, path: format!("/{}", clean_path) })
        }
        Err(e) => Some(ServerMessage::Error {
            code: ErrorCode::InternalError,
            message: e.to_string(),
        }),
    }
}