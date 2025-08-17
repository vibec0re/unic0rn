//! Unic0rn SDK for WASI applications
//! 
//! Provides types and helpers for building WASI apps for the Unic0rn platform

use serde::{Serialize, Deserialize};

/// App metadata - matches unic0rn_data::AppAbout
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppAbout {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
}

impl AppAbout {
    pub fn new(name: impl Into<String>, version: impl Into<String>, author: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            author: author.into(),
            description: description.into(),
        }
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

/// Helper macro to export app metadata
#[macro_export]
macro_rules! export_app_about {
    ($about:expr) => {
        #[no_mangle]
        pub extern "C" fn get_app_about() -> $crate::AppBuffer {
            $crate::AppBuffer::from_cbor(&$about)
        }
    };
}

/// Helper macro to create a simple WASI app with metadata
#[macro_export]
macro_rules! wasi_app {
    (
        name: $name:expr,
        version: $version:expr,
        author: $author:expr,
        description: $desc:expr,
        main: $main_fn:expr
    ) => {
        use $crate::{AppAbout, AppBuffer};
        
        fn main() {
            $main_fn();
        }
        
        #[no_mangle]
        pub extern "C" fn get_app_about() -> AppBuffer {
            let about = AppAbout::new($name, $version, $author, $desc);
            AppBuffer::from_cbor(&about)
        }
    };
}

/// Helper to print with emoji support (just re-exports println for WASI)
#[macro_export]
macro_rules! unic0rn_print {
    ($($arg:tt)*) => {
        println!($($arg)*);
    };
}

/// Helper to create formatted output
pub fn format_banner(text: &str) -> String {
    format!("🦄 {} 🦄", text)
}

/// Helper to format success messages
pub fn success(msg: &str) -> String {
    format!("✅ {}", msg)
}

/// Helper to format info messages  
pub fn info(msg: &str) -> String {
    format!("ℹ️  {}", msg)
}

/// Helper to format warning messages
pub fn warning(msg: &str) -> String {
    format!("⚠️  {}", msg)
}

/// Helper to format error messages
pub fn error(msg: &str) -> String {
    format!("❌ {}", msg)
}