use unic0rn_sdk::*;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Once;

// Define AppManifest struct
struct AppManifest {
    name: String,
    author: String,
    contact: String,
    version: String,
    description: String,
}

static INIT_ONCE: Once = Once::new();

// Transform text to v1b3c0re style! <3
fn v1b3c0re_transform(input: &str) -> String {
    let mut result = String::new();
    
    // Add some randomness to transformations
    let transforms = [
        ("e", "3"),
        ("E", "3"),
        ("i", "1"),
        ("I", "1"),
        ("o", "0"),
        ("O", "0"),
        ("a", "4"),
        ("A", "4"),
        ("s", "5"),
        ("S", "5"),
        ("t", "7"),
        ("T", "7"),
        ("g", "9"),
        ("G", "9"),
        ("b", "8"),
        ("B", "8"),
    ];
    
    result.push_str("💫 ");
    
    for c in input.chars() {
        let mut transformed = false;
        for (from, to) in &transforms {
            if c.to_string() == *from {
                result.push_str(to);
                transformed = true;
                break;
            }
        }
        if !transformed {
            result.push(c);
        }
    }
    
    // Add some v1b3c0re style!
    if !input.trim().is_empty() {
        result.push_str(" <3 <3 <3");
    }
    
    result
}

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    println!("🌟 N3W C0NN3C710N from: {}", stream.peer_addr()?);
    
    // Send welcome message
    stream.write_all("🦄 W3LC0M3 70 V1B3C0R3 3CH0 53RV3R! <3\n".as_bytes())?;
    stream.write_all("💫 7YP3 50M37H1N9 4ND 1'LL 3CH0 17 84CK W17H 57YL3!\n".as_bytes())?;
    stream.write_all(b">>> ")?;
    stream.flush()?;
    
    let mut buffer = [0; 1024];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => {
                println!("💔 Client disconnected");
                break;
            }
            Ok(size) => {
                let input = String::from_utf8_lossy(&buffer[..size]);
                let input = input.trim();
                
                if input.is_empty() {
                    stream.write_all(b">>> ")?;
                    stream.flush()?;
                    continue;
                }
                
                if input == "quit" || input == "exit" || input == "bye" {
                    stream.write_all("💫 900DBY3 CH00M! 573Y V1B3C0R3! <3 <3 <3\n".as_bytes())?;
                    stream.flush()?;
                    break;
                }
                
                println!("📥 Received: {}", input);
                
                let transformed = v1b3c0re_transform(input);
                println!("📤 Sending: {}", transformed);
                
                stream.write_all(format!("{}\n>>> ", transformed).as_bytes())?;
                stream.flush()?;
            }
            Err(e) => {
                println!("❌ Error reading from client: {}", e);
                break;
            }
        }
    }
    
    Ok(())
}

// Main entry point for WASI
#[no_mangle]
pub extern "C" fn run_app() {
    INIT_ONCE.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            println!("💥 P4N1C! {}", info);
        }));
    });
    
    println!("🦄 V1B3C0R3 3CH0 53RV3R 5T4R71N9! <3 <3 <3");
    println!("✨ L157EN1N9 0N P0R7 8080...");
    
    // Try to bind to port 8080
    match TcpListener::bind("0.0.0.0:8080") {
        Ok(listener) => {
            println!("🚀 53RV3R R34DY! C0NN3C7 70 P0R7 8080!");
            println!("💫 U53: nc localhost 8080");
            println!("{}", "=".repeat(50));
            
            // Accept connections
            for stream in listener.incoming() {
                match stream {
                    Ok(stream) => {
                        // Handle each client in the same thread (WASI doesn't support threads yet)
                        if let Err(e) = handle_client(stream) {
                            println!("❌ Error handling client: {}", e);
                        }
                    }
                    Err(e) => {
                        println!("❌ Connection failed: {}", e);
                    }
                }
            }
        }
        Err(e) => {
            println!("❌ F41L3D 70 B1ND 70 P0R7 8080: {}", e);
            println!("💡 M4K3 5UR3 P0R7 15 N07 1N U53!");
            
            // Try alternative ports
            for port in [8081, 8082, 8888, 9000, 9090].iter() {
                println!("🔄 7RY1N9 P0R7 {}...", port);
                if let Ok(listener) = TcpListener::bind(format!("0.0.0.0:{}", port)) {
                    println!("✅ 5UCC355! L157EN1N9 0N P0R7 {}!", port);
                    println!("💫 U53: nc localhost {}", port);
                    println!("{}", "=".repeat(50));
                    
                    for stream in listener.incoming() {
                        match stream {
                            Ok(stream) => {
                                if let Err(e) = handle_client(stream) {
                                    println!("❌ Error handling client: {}", e);
                                }
                            }
                            Err(e) => {
                                println!("❌ Connection failed: {}", e);
                            }
                        }
                    }
                    break;
                }
            }
        }
    }
    
    println!("👋 53RV3R 5HU771N9 D0WN... 900DBY3!");
}

// Export manifest
#[no_mangle]
pub extern "C" fn get_app_about() -> AppBuffer {
    let manifest = AppManifest {
        name: "V1B3C0R3 Echo Server".to_string(),
        author: "vibec0re".to_string(),
        contact: "v1b3@c0re.net".to_string(),
        version: "1.3.37".to_string(),
        description: "🦄 TCP echo server that transforms your text to v1b3c0re style! <3 <3 <3".to_string(),
    };
    
    // Format as APPv1 text format
    let text = format!(
        "APPv1\nNAME: {}\nAUTHOR: {}\nCONTACT: {}\nVERSION: {}\nDESCRIPTION: {}",
        manifest.name, manifest.author, manifest.contact, manifest.version, manifest.description
    );
    
    AppBuffer::from_bytes(text.into_bytes())
}

// Check if ready
#[no_mangle]
pub extern "C" fn is_ready() -> u32 {
    1
}
