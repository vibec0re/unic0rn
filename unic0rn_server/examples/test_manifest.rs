use std::sync::Arc;
use unic0rn_server::runner::runtime_manager::RuntimeManager;
use unic0rn_server::runner::manifest_extractor::ManifestExtractor;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    
    // Initialize
    let config = unic0rn_server::config::Config::default();
    let runtime_manager = Arc::new(RuntimeManager::new(&config.runner));
    let extractor = ManifestExtractor::new(runtime_manager);
    
    // Read WASM file
    let wasm_path = "../target/wasm32-wasip2/release/unic0rn_hello_server.wasm";
    let wasm_bytes = std::fs::read(wasm_path)?;
    
    println!("🧪 Testing manifest extraction for: {}", wasm_path);
    println!("📦 WASM size: {} bytes", wasm_bytes.len());
    
    // Extract manifest
    match extractor.extract_from_wasm(&wasm_bytes).await {
        Ok(manifest) => {
            println!("✅ Manifest extracted successfully!");
            println!("   NAME: {}", manifest.name);
            println!("   AUTHOR: {}", manifest.author);
            println!("   CONTACT: {}", manifest.contact);
            println!("   VERSION: {}", manifest.version);
            println!("   DESCRIPTION: {}", manifest.description);
        }
        Err(e) => {
            println!("❌ Failed to extract manifest: {}", e);
        }
    }
    
    Ok(())
}