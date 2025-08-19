fn main() {
    println!("🚀 P2 TEST OUTPUT START!");
    println!("Line 1: Testing output capture");
    eprintln!("STDERR: Error output test");
    println!("Line 2: More output");
    
    for i in 1..=5 {
        println!("Count: {}", i);
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    
    println!("🏁 P2 TEST OUTPUT END!");
}