use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

// Transform text to v1b3c0re style! <3
fn v1b3c0re_transform(input: &str) -> String {
    let mut result = String::new();
    
    let transforms = [
        ("e", "3"), ("E", "3"),
        ("i", "1"), ("I", "1"),
        ("o", "0"), ("O", "0"),
        ("a", "4"), ("A", "4"),
        ("s", "5"), ("S", "5"),
        ("t", "7"), ("T", "7"),
        ("g", "9"), ("G", "9"),
        ("b", "8"), ("B", "8"),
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
    
    result.push_str(" <3 <3 <3\n");
    result
}

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    println!("📡 New connection from: {:?}", stream.peer_addr()?);
    
    let mut buffer = [0; 1024];
    
    loop {
        match stream.read(&mut buffer)? {
            0 => {
                println!("👋 Client disconnected");
                break;
            }
            n => {
                let input = String::from_utf8_lossy(&buffer[..n]);
                let trimmed = input.trim();
                
                if trimmed.is_empty() {
                    continue;
                }
                
                println!("📥 Received: {}", trimmed);
                
                if trimmed == "quit" || trimmed == "exit" {
                    stream.write_all("👋 9008y3! <3\n".as_bytes())?;
                    break;
                }
                
                let response = v1b3c0re_transform(trimmed);
                println!("📤 Sending: {}", response.trim());
                
                stream.write_all(response.as_bytes())?;
                stream.flush()?;
            }
        }
    }
    
    Ok(())
}

fn main() {
    // Check if we're in manifest stage
    if std::env::var("UCRN_STAGE").as_deref() == Ok("manifest") {
        println!("APPv1");
        println!("NAME: v1b3c0re Echo Server");
        println!("AUTHOR: vibec0re");
        println!("CONTACT: vibes@c0re.net");
        println!("VERSION: 1.3.3.7");
        println!("DESCRIPTION: WASI P2 TCP echo server with v1b3c0re transformation on port 1337");
        return;
    }
    
    println!("🦄 V1B3C0RE ECH0 SERVER! <3 <3 <3");
    println!("Hiiiiii <3 <3 <3");
    
    // Try to bind directly - IT WORKS!!!
    match TcpListener::bind("0.0.0.0:1337") {
        Ok(listener) => {
            println!("✅ PORT 1337!");
            println!("💫 nc localhost 1337");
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
        }
        Err(e) => {
            println!("❌ Failed to bind: {}", e);
            println!("😢 Error details: {:?}", e);
        }
    }
    
    println!("👋 Server shutting down");
}
