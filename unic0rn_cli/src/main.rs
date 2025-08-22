use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::*;
use futures_util::{SinkExt, StreamExt};
use std::io::Write;
use std::path::PathBuf;
use tokio::fs;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use unic0rn_data::*;
use uuid::Uuid;

#[derive(Parser)]
#[command(name = "unic0rn")]
#[command(about = "🦄 Unic0rn WebRunner CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, default_value = "ws://localhost:3030/ws")]
    server: String,
}

#[derive(Subcommand)]
enum Commands {
    /// List all apps
    List,

    /// Upload and run a WASM app
    Upload {
        /// Path to WASM file
        path: PathBuf,

        /// App name
        #[arg(short, long)]
        name: Option<String>,
    },
    
    /// Upload and run a Python script
    UploadPython {
        /// Path to Python file
        path: PathBuf,
    },

    /// Start an app
    Start {
        /// App UUID
        uuid: Uuid,
    },

    /// Stop an app
    Stop {
        /// App UUID
        uuid: Uuid,
    },

    /// Test upload and run the hello app
    Test,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    println!("{}", "🦄 Unic0rn WebRunner CLI".bright_cyan().bold());
    println!(
        "{}",
        format!("Connecting to: {}", cli.server).bright_black()
    );

    let (ws_stream, _) = connect_async(&cli.server).await?;
    let (mut write, mut read) = ws_stream.split();

    match cli.command {
        Commands::List => {
            println!("{}", "📋 Listing apps...".yellow());

            let msg = ClientMessage::ListApps;
            let bytes = serde_cbor::to_vec(&msg)?;
            write.send(Message::Binary(bytes)).await?;

            if let Some(Ok(Message::Binary(data))) = read.next().await {
                if let Ok(ServerMessage::AppList(apps)) =
                    serde_cbor::from_slice::<ServerMessage>(&data)
                {
                    println!("\n{}", format!("Found {} apps:", apps.len()).green());
                    for app in apps {
                        let status = match app.status {
                            AppStatus::Running { pid, .. } => {
                                format!("🟢 Running (PID: {})", pid).green()
                            }
                            AppStatus::Stopped => "⚫ Stopped".bright_black(),
                            AppStatus::Crashed { .. } => "🔴 Crashed".red(),
                            _ => "❓ Unknown".yellow(),
                        };
                        println!(
                            "  {} {} - {} {}",
                            app.metadata.uuid.to_string().bright_black(),
                            app.metadata.about.name.bright_white(),
                            app.metadata.about.version,
                            status
                        );

                        // Show saved output history
                        if !app.output_history.is_empty() {
                            println!("    📜 Saved output: {} lines", app.output_history.len());
                        }
                    }
                }
            }
        }

        Commands::UploadPython { path } => {
            println!("{}", format!("🐍 Uploading Python script {}...", path.display()).yellow());

            let script_content = fs::read(&path).await?;
            println!("{}", format!("  Size: {} bytes", script_content.len()).bright_black());

            let script_name = path.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("app.py")
                .to_string();

            let msg = ClientMessage::AddPythonApp {
                script_name: script_name.clone(),
                script_content,
                run_group: None,
            };
            let bytes = serde_cbor::to_vec(&msg)?;
            write.send(Message::Binary(bytes)).await?;

            // Wait for response and auto-start
            while let Some(Ok(Message::Binary(data))) = read.next().await {
                if let Ok(msg) = serde_cbor::from_slice::<ServerMessage>(&data) {
                    eprintln!("🔍 CLI received message: {:?}", msg);
                    match msg {
                        ServerMessage::AppAdded { uuid } => {
                            println!("{}", format!("✅ Python app uploaded! UUID: {}", uuid).green());

                            // Auto-start the app
                            println!("{}", "🚀 Starting Python app...".yellow());
                            let start_msg = ClientMessage::StartApp { uuid };
                            let bytes = serde_cbor::to_vec(&start_msg)?;
                            write.send(Message::Binary(bytes)).await?;

                            // Wait for start confirmation and output
                            let mut app_started = false;
                            while let Some(Ok(Message::Binary(data))) = read.next().await {
                                if let Ok(msg) = serde_cbor::from_slice::<ServerMessage>(&data) {
                                    match msg {
                                        ServerMessage::AppStarted { uuid, pid } => {
                                            println!("{}", format!("✅ Python app started! PID: {}", pid).green());
                                            app_started = true;
                                        }
                                        ServerMessage::StdioOutput { output_type, data, .. } => {
                                            let output = String::from_utf8_lossy(&data);
                                            match output_type {
                                                OutputType::Stdout => print!("{}", output),
                                                OutputType::Stderr => eprint!("{}", output.red()),
                                            }
                                            std::io::stdout().flush()?;
                                        }
                                        ServerMessage::AppStopped { reason, .. } => {
                                            println!("\n{}", format!("App stopped: {:?}", reason).yellow());
                                            break;
                                        }
                                        ServerMessage::Error { message, .. } => {
                                            println!("{}", format!("❌ Error: {}", message).red());
                                            break;
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            break;
                        }
                        ServerMessage::Error { message, .. } => {
                            println!("{}", format!("❌ Error: {}", message).red());
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }
        
        Commands::Upload { path, name } => {
            println!("{}", format!("📤 Uploading {}...", path.display()).yellow());

            let wasm = fs::read(&path).await?;
            println!("{}", format!("  Size: {} bytes", wasm.len()).bright_black());

            let app_name = name.unwrap_or_else(|| {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("uploaded_app")
                    .to_string()
            });

            let metadata = AppMetadata::new(
                app_name.clone(),
                "1.0.0".to_string(),
                "CLI User".to_string(),
                "Uploaded via CLI".to_string(),
            );

            let msg = ClientMessage::AddApp {
                meta: metadata,
                wasm,
            };
            let bytes = serde_cbor::to_vec(&msg)?;
            write.send(Message::Binary(bytes)).await?;

            // Wait for response and auto-start
            while let Some(Ok(Message::Binary(data))) = read.next().await {
                if let Ok(msg) = serde_cbor::from_slice::<ServerMessage>(&data) {
                    eprintln!("🔍 CLI received message: {:?}", msg);
                    match msg {
                        ServerMessage::AppAdded { uuid } => {
                            println!("{}", format!("✅ App uploaded! UUID: {}", uuid).green());

                            // Auto-start the app
                            println!("{}", "🚀 Starting app...".yellow());
                            let start_msg = ClientMessage::StartApp { uuid };
                            let bytes = serde_cbor::to_vec(&start_msg)?;
                            write.send(Message::Binary(bytes)).await?;

                            // Subscribe to output
                            let sub_msg = ClientMessage::SubscribeToApp { uuid };
                            let bytes = serde_cbor::to_vec(&sub_msg)?;
                            write.send(Message::Binary(bytes)).await?;
                        }
                        ServerMessage::AppStarted { uuid, pid } => {
                            println!("{}", format!("✅ App started! PID: {}", pid).green());
                            println!("{}", "📺 Waiting for output...".bright_black());
                        }
                        ServerMessage::StdioOutput {
                            uuid: _,
                            output_type: _,
                            data,
                        } => {
                            eprintln!("🔍 CLI received StdioOutput: {} bytes", data.len());
                            let output = String::from_utf8_lossy(&data);
                            print!("{}", output.bright_white());
                            std::io::stdout().flush()?;
                        }
                        ServerMessage::AppStopped { uuid: _, reason } => {
                            println!(
                                "{}",
                                format!("⏹️  App stopped: {:?}", reason).bright_black()
                            );
                            break;
                        }
                        ServerMessage::Error { code, message } => {
                            println!("{}", format!("❌ Error {:?}: {}", code, message).red());
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }

        Commands::Start { uuid } => {
            println!("{}", format!("🚀 Starting app {}...", uuid).yellow());

            let msg = ClientMessage::StartApp { uuid };
            let bytes = serde_cbor::to_vec(&msg)?;
            write.send(Message::Binary(bytes)).await?;

            // Subscribe to output
            let sub_msg = ClientMessage::SubscribeToApp { uuid };
            let bytes = serde_cbor::to_vec(&sub_msg)?;
            write.send(Message::Binary(bytes)).await?;

            while let Some(Ok(Message::Binary(data))) = read.next().await {
                if let Ok(msg) = serde_cbor::from_slice::<ServerMessage>(&data) {
                    match msg {
                        ServerMessage::AppStarted { uuid: _, pid } => {
                            println!("{}", format!("✅ App started! PID: {}", pid).green());
                        }
                        ServerMessage::StdioOutput {
                            uuid: _,
                            output_type: _,
                            data,
                        } => {
                            let output = String::from_utf8_lossy(&data);
                            print!("{}", output.bright_white());
                        }
                        ServerMessage::Error { code, message } => {
                            println!("{}", format!("❌ Error {:?}: {}", code, message).red());
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }

        Commands::Stop { uuid } => {
            println!("{}", format!("⏹️  Stopping app {}...", uuid).yellow());

            let msg = ClientMessage::StopApp { uuid };
            let bytes = serde_cbor::to_vec(&msg)?;
            write.send(Message::Binary(bytes)).await?;

            if let Some(Ok(Message::Binary(data))) = read.next().await {
                if let Ok(ServerMessage::AppStopped { uuid: _, reason }) =
                    serde_cbor::from_slice::<ServerMessage>(&data)
                {
                    println!("{}", format!("✅ App stopped: {:?}", reason).green());
                }
            }
        }

        Commands::Test => {
            println!("{}", "🧪 Testing with hello WASM app...".bright_magenta());

            let wasm_path = PathBuf::from(
                "/c0de/project/target/wasm32-unknown-unknown/release/unic0rn_hello.wasm",
            );

            if !wasm_path.exists() {
                println!("{}", "❌ Hello WASM not found! Build it first:".red());
                println!("{}", "   cd /c0de/project/unic0rn_hello && cargo build --target wasm32-unknown-unknown --release".bright_black());
                return Ok(());
            }

            let wasm = fs::read(&wasm_path).await?;
            println!(
                "{}",
                format!("📦 Loaded WASM: {} bytes", wasm.len()).bright_black()
            );

            let metadata = AppMetadata::new(
                "Hello Test".to_string(),
                "1.0.0".to_string(),
                "Vibec0re".to_string(),
                "Test WASM app with stdout".to_string(),
            );

            let app_uuid = metadata.uuid;

            // Upload app
            let msg = ClientMessage::AddApp {
                meta: metadata,
                wasm,
            };
            let bytes = serde_cbor::to_vec(&msg)?;
            write.send(Message::Binary(bytes)).await?;

            println!("{}", "📤 Sent upload...".yellow());

            // Handle messages
            while let Some(Ok(Message::Binary(data))) = read.next().await {
                if let Ok(msg) = serde_cbor::from_slice::<ServerMessage>(&data) {
                    match msg {
                        ServerMessage::AppAdded { uuid } => {
                            println!("{}", format!("✅ App added! UUID: {}", uuid).green());

                            // Start the app
                            let start_msg = ClientMessage::StartApp { uuid };
                            let bytes = serde_cbor::to_vec(&start_msg)?;
                            write.send(Message::Binary(bytes)).await?;

                            // Subscribe to output
                            let sub_msg = ClientMessage::SubscribeToApp { uuid };
                            let bytes = serde_cbor::to_vec(&sub_msg)?;
                            write.send(Message::Binary(bytes)).await?;

                            println!("{}", "🚀 Started and subscribed!".green());
                        }
                        ServerMessage::AppStarted { uuid: _, pid } => {
                            println!("{}", format!("✅ Running! PID: {}", pid).green());
                            println!("{}", "📺 OUTPUT:".bright_cyan());
                            println!("{}", "─".repeat(40).bright_black());
                        }
                        ServerMessage::StdioOutput {
                            uuid: _,
                            output_type: _,
                            data,
                        } => {
                            let output = String::from_utf8_lossy(&data);
                            print!("{}", output.bright_white());
                        }
                        ServerMessage::Error { code, message } => {
                            println!("{}", format!("❌ Error {:?}: {}", code, message).red());
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    Ok(())
}
