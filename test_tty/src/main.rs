use std::io::{self, BufRead, Write};

fn main() {
    // Print manifest for UCRN_STAGE
    if std::env::var("UCRN_STAGE").unwrap_or_default() == "manifest" {
        println!("APPv1");
        println!("NAME: TTY Echo Test");
        println!("VERSION: 1.0.0");
        println!("AUTHOR: UNIC0RN");
        println!("DESCRIPTION: Interactive TTY echo test app");
        println!("CONTACT: tty@unic0rn.dev");
        return;
    }

    println!("🦄 TTY Echo Test - Interactive Mode!");
    println!("Type anything and press Enter to echo it back.");
    println!("Type 'exit' to quit.\n");
    
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    
    loop {
        // Print prompt
        print!("> ");
        stdout.flush().unwrap();
        
        // Read line from stdin
        let mut buffer = String::new();
        match stdin.lock().read_line(&mut buffer) {
            Ok(0) => {
                // EOF
                println!("\nGoodbye!");
                break;
            }
            Ok(_) => {
                let input = buffer.trim();
                
                if input == "exit" {
                    println!("Goodbye!");
                    break;
                }
                
                // Echo back with formatting
                println!("Echo: {}", input);
                
                // Special commands
                match input {
                    "hello" => println!("🦄 Hello from UNIC0RN!"),
                    "time" => println!("⏰ The time is... WASI time!"),
                    "rainbow" => println!("🌈 R A I N B O W 🌈"),
                    _ => {}
                }
            }
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                break;
            }
        }
    }
    
    println!("🦄 TTY Echo Test Complete!");
}