// Pure WASI Command Application with the new #[unic0rn] macro! 🚀

use unic0rn_sdk::{unic0rn, format_banner, success, info};

use std::{thread, time::Duration};
use std::io::{self, Write};

#[unic0rn(
    name = "App01",
    author = "Anniieee",
    contact = "contact @inf here",
    version = "42.2.3 REV 1337",
    description = "Pure WASI Command app demonstrating the new macro-based architecture!"
)]
fn main() {
    println!("hiiiii there!!");

    println!("{}", format_banner("Hello from Pure WASI Command App!"));
    println!("{}", success("Standard WASI binary with clean macro!"));
    println!("{}", info("Environment-based stages working!"));
    
    println!("👋 Vibec0re!");
    
    // Test file system access!
    test_storage();
    
    // We can use all std features!
    let vec = vec![1, 2, 3, 4, 5];
    for num in vec {
        let parity = if num % 2 == 0 { "even" } else { "odd" };
        println!("🔢 Count: {} - {}", num, parity);
        io::stdout().flush().unwrap();  // Flush to enable streaming!
        thread::sleep(Duration::from_millis(1200));
    }
    
    // Heap allocation with std!
    let heap_string = format!("🔧 Hex numbers: 0x{:X}, 0x{:x}", 255, 255);
    println!("{}", heap_string);
    
    // std formatting!
    println!("💫 WASI VIBEC0RE COMPLETE!");
    println!("📊 Padded: {:>10} | {:<10} | {:^10}", "right", "left", "center");
    
    // Show we're stage-aware
    println!("🎭 Running in MAIN stage with the new #[unic0rn] macro!");

    println!("!!STAY V1B3C0R3!!")
}

fn test_storage() {
    use std::fs;
    
    println!("📁 Testing sandboxed filesystem access...");
    
    // Try to read it back
    match fs::read_to_string("/test.txt") {
        Ok(content) => println!("📖 Read from /test.txt: {}", content),
        Err(e) => println!("❌ Failed to read /test.txt: {}", e),
    }
    
    // Try to create a JSON file
    let json_data = r#"{"message": "Hello from WASI!", "emoji": "🦄"}"#;
    match fs::write("/data.json", json_data) {
        Ok(_) => println!("{}", success("Created /data.json")),
        Err(e) => println!("❌ Failed to write /data.json: {}", e),
    }
    
    // List files in root
    match fs::read_dir("/") {
        Ok(entries) => {
            println!("📂 Files in storage:");
            for entry in entries {
                if let Ok(entry) = entry {
                    println!("  - {}", entry.file_name().to_string_lossy());
                }
            }
        }
        Err(e) => println!("❌ Failed to list directory: {}", e),
    }
}
