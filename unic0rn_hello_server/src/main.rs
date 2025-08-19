use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Once;
#[cfg(target_os = "wasi")]
use std::os::wasi::io::{FromRawFd, RawFd};
#[cfg(not(target_os = "wasi"))]
use std::os::unix::io::{FromRawFd, RawFd};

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

// Main entry point for WASI command module
fn main() {
    INIT_ONCE.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            println!("💥 P4N1C! {}", info);
        }));
    });
    
    // Check if we're in manifest stage
    if std::env::var("UCRN_STAGE").as_deref() == Ok("manifest") {
        // Output manifest for Unic0rn platform
        println!("APPv1");
        println!("NAME: v1b3c0re Echo Server");
        println!("AUTHOR: vibec0re");
        println!("CONTACT: vibes@c0re.net");
        println!("VERSION: 1.0.0");
        println!("DESCRIPTION: TCP echo server with v1b3c0re text transformation");
        println!("LISTEN_PORTS: 9090");  // Declare the port we need!
        return;
    }
    
    println!("🦄 V1B3C0R3 3CH0 53RV3R 5T4R71N9! <3 <3 <3");
    
    // Check for preopened socket from Unic0rn platform
    if let Ok(fd_str) = std::env::var("UCRN_SOCKET_FD1") {
        if let Ok(fd) = fd_str.parse::<RawFd>() {
            // Use preopened socket!
            unsafe {
                let listener = TcpListener::from_raw_fd(fd);
                if let Ok(port) = std::env::var("UCRN_SOCKET_PORT1") {
                    println!("🚀 U51N9 PR30P3N3D 50CK37 0N P0R7 {}! (FD {})", port, fd);
                } else {
                    println!("🚀 U51N9 PR30P3N3D 50CK37! (FD {})", fd);
                }
                println!("💫 U53: nc localhost {}", std::env::var("UCRN_SOCKET_PORT1").unwrap_or_else(|_| "8080".to_string()));
                println!("{}", "=".repeat(50));
                
                // Accept connections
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
                return;
            }
        }
    }
    
    println!("👋 53RV3R 5HU771N9 D0WN... 900DBY3!");
}
