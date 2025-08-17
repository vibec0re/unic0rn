// Clean WASI app using unic0rn_sdk!

use unic0rn_sdk::{AppAbout, AppBuffer, format_banner, success, info, unic0rn_print};

fn main() {
    unic0rn_print!("{}", format_banner("Hello from Unic0rn WASI"));
    unic0rn_print!("{}", success("Full std library power!"));
    unic0rn_print!("{}", info("No more no_std complexity!"));
    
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

// Export metadata using SDK
#[no_mangle]
pub extern "C" fn get_app_about() -> AppBuffer {
    AppBuffer::from_cbor(&create_about())
}