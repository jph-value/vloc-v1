mod webkit_view;

use anyhow::{Context, Result};
use clap::Parser;
use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex};
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

#[derive(Parser, Debug)]
#[command(name = "tab-process")]
#[command(about = "Sandboxed tab process for secure browser")]
struct Args {
    /// Unix socket path for IPC
    #[arg(long)]
    socket: String,

    /// Tab ID
    #[arg(long)]
    tab_id: String,

    /// Disable sandbox (for debugging)
    #[arg(long)]
    no_sandbox: bool,
}

fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let args = Args::parse();
    let tab_id = Uuid::parse_str(&args.tab_id).context("Invalid tab ID")?;

    tracing::info!("Tab process starting with ID: {}", tab_id);

    // Apply sandbox before doing anything else (unless disabled)
    if !args.no_sandbox {
        tracing::info!("Applying sandbox...");
        
        // Note: Full sandboxing requires being run as root or with proper capabilities
        // For now, we'll apply what we can without root
        let sandbox_config = secure_browser::sandbox::SandboxConfig::default();
        
        // Check if we can sandbox
        match secure_browser::sandbox::check_sandbox_support() {
            Ok(true) => {
                tracing::info!("Sandbox support available");
                // Apply sandbox
                if let Err(e) = secure_browser::sandbox::apply_sandbox(&sandbox_config) {
                    tracing::warn!("Failed to apply full sandbox: {}. Continuing with limited protection.", e);
                }
            }
            Ok(false) => {
                tracing::warn!("Limited sandbox support. Some features may not work.");
            }
            Err(e) => {
                tracing::warn!("Failed to check sandbox support: {}", e);
            }
        }
    } else {
        tracing::warn!("Sandbox disabled (--no-sandbox)");
    }

    // Listen on the Unix socket
    tracing::info!("Binding to socket: {}", args.socket);
    let listener = UnixListener::bind(&args.socket)
        .context("Failed to bind to Unix socket")?;

    // Accept a connection from the main process
    tracing::info!("Waiting for main process connection...");
    let (stream, _) = listener.accept().context("Failed to accept connection")?;
    tracing::info!("Connected to main process");

    // Create IPC channel
    let ipc = secure_browser::ipc::IpcChannel::new(stream)?;
    let ipc = Arc::new(Mutex::new(ipc));

    // Initialize GTK
    gtk::init().context("Failed to initialize GTK")?;

    // Create and run the WebKit view
    webkit_view::run(tab_id, ipc)?;

    // Cleanup
    tracing::info!("Tab process {} shutting down", tab_id);
    let _ = std::fs::remove_file(&args.socket);

    Ok(())
}
