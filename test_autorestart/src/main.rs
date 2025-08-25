use std::time::Duration;
use std::thread;

fn main() {
    println!("🔄 Auto-restart test app starting...");
    println!("⏱️ Running for 3 seconds...");
    
    for i in 1..=3 {
        println!("  {}...", i);
        thread::sleep(Duration::from_secs(1));
    }
    
    println!("✅ Exiting normally (return code 0)");
    println!("   If auto-restart is enabled, I'll be back!");
}