//! Unic0rn SDK for WASI applications
//!
//! Provides types and helpers for building WASI apps for the Unic0rn platform

use serde::{Deserialize, Serialize};
use std::env;

// Re-export the macro
pub use unic0rn_macros::unic0rn;

/// Execution stage for WASI apps
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// Output manifest to stdout
    Manifest,
    /// Run main application logic
    Main,
}

/// Get current execution stage from UCRN_STAGE environment variable
pub fn get_stage() -> Stage {
    match env::var("UCRN_STAGE").as_deref() {
        Ok("manifest") => Stage::Manifest,
        _ => Stage::Main,
    }
}

/// App manifest for the platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppManifest {
    pub name: String,
    pub author: String,
    pub contact: String,
    pub version: String,
    pub description: String,
}

impl AppManifest {
    pub fn new(
        name: impl Into<String>,
        author: impl Into<String>,
        contact: impl Into<String>,
        version: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            author: author.into(),
            contact: contact.into(),
            version: version.into(),
            description: description.into(),
        }
    }

    /// Output manifest in the standard format to stdout
    pub fn output(&self) {
        println!("APPv1");
        println!("NAME: {}", self.name);
        println!("AUTHOR: {}", self.author);
        println!("CONTACT: {}", self.contact);
        println!("VERSION: {}", self.version);
        println!("DESCRIPTION: {}", self.description);
    }
}

/// Generic buffer for returning data from WASI to host
#[repr(C)]
pub struct AppBuffer {
    pub ptr: *const u8,
    pub size: usize,
}

impl AppBuffer {
    /// Create buffer from bytes
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let size = bytes.len();
        let ptr = Box::leak(bytes.into_boxed_slice()).as_ptr();
        Self { ptr, size }
    }

    /// Create buffer from serializable data using CBOR
    pub fn from_cbor<T: Serialize>(data: &T) -> Self {
        let bytes = serde_cbor::to_vec(data).unwrap_or_default();
        Self::from_bytes(bytes)
    }
}
