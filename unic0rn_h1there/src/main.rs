// Pure WASI Command Application with the new #[unic0rn] macro! 🚀

use unic0rn_sdk::{unic0rn};

use std::{thread, time::Duration};
use std::fs;

#[unic0rn(
    name = "App02 - Hi<3",
    author = "Anniieee",
    contact = "contact @inf here",
    version = "r0.0.1",
    description = "Read from /test.txt print! beVib3c0re!"
)]
fn main() {
    println!("💫 LET'S FUCKING VIBEC0RE GOOOOOO!");

    let mut i = 0;
    loop {
        i += 1;
        match fs::read_to_string("/test.txt") {
            Ok(content) => println!("📖 Read from /test.txt: {}", content),
            Err(e) => println!("❌ Failed to read /test.txt: {}", e),
        }
        thread::sleep(Duration::from_millis(500));
        println!("!!STAY V1B3C0R3-{}!!", i);
    }
    
}
    
