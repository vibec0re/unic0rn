use std::io::{Read, Write};
use std::net::TcpStream;

fn main() {
    println!("🔌 Testing TCP connection to localhost:9090...");
    
    match TcpStream::connect("127.0.0.1:9090") {
        Ok(mut stream) => {
            println!("✅ Connected to server!");
            
            // Test 1: Send hello
            let msg = "hello world\n";
            println!("📤 Sending: {}", msg.trim());
            stream.write_all(msg.as_bytes()).unwrap();
            
            let mut buffer = [0; 1024];
            let n = stream.read(&mut buffer).unwrap();
            println!("📥 Received: {}", String::from_utf8_lossy(&buffer[..n]).trim());
            
            // Test 2: Send vibec0re
            let msg = "vibec0re test\n";
            println!("📤 Sending: {}", msg.trim());
            stream.write_all(msg.as_bytes()).unwrap();
            
            let n = stream.read(&mut buffer).unwrap();
            println!("📥 Received: {}", String::from_utf8_lossy(&buffer[..n]).trim());
            
            println!("✅ Test complete!");
        }
        Err(e) => {
            println!("❌ Connection failed: {}", e);
            println!("😢 Server not listening on port 9090");
        }
    }
}