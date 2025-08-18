// WASI Library - full I/O support + custom exports! 🚀

use unic0rn_sdk::{AppAbout, format_banner, success, info, unic0rn_print};

// Main entry point - exported for the server to call!
#[export_name = "run_app"]
pub extern "C" fn run_app() {
    println!("hiiiii there!!");

    unic0rn_print!("{}", format_banner("Hello from Unic0rn WASI Library!"));
    unic0rn_print!("{}", success("Full std library power!"));
    unic0rn_print!("{}", info("Custom exports + WASI I/O!"));
    
    let about = create_about();
    unic0rn_print!("👋 Hello, {}! Version: {}", about.author, about.version);
    
    // We can use all std features!
    let vec = vec![1, 2, 3, 4, 5];
    for num in vec {
        let parity = if num % 2 == 0 { "even" } else { "odd" };
        unic0rn_print!("🔢 Count: {} - {}", num, parity);
    }
    
    // Heap allocation is easy with std!
    let heap_string = format!("🔧 Hex numbers: 0x{:X}, 0x{:x}", 255, 255);
    unic0rn_print!("{}", heap_string);
    
    // std formatting!
    unic0rn_print!("💫 WASI VIBEC0RE COMPLETE!");
    unic0rn_print!("📊 Padded: {:>10} | {:<10} | {:^10}", "right", "left", "center");
}

fn create_about() -> AppAbout {
    AppAbout::new(
        "Unic0rn WASI Hello",
        "42",
        "Vibec0re",
        "Pure WASI app using SDK!"
    )
}

// Export metadata function using AppBuffer! 
pub extern "C" fn get_app_about() -> unic0rn_sdk::AppBuffer {
    let about = create_about();
    unic0rn_sdk::AppBuffer::from_cbor(&about)
}

// Optional: Export to check if app is ready
pub extern "C" fn is_ready() -> i32 {
    1 // Always ready!
}
