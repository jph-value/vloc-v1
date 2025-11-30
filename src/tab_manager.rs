use crate::ipc::{IpcChannel, MainToTab, TabToMain};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command};
use uuid::Uuid;

/// Information about a single tab
#[derive(Debug, Clone)]
pub struct TabInfo {
    pub id: Uuid,
    pub title: String,
    pub url: String,
    pub loading: bool,
    pub progress: f64,
}

impl TabInfo {
    pub fn new(id: Uuid) -> Self {
        Self {
            id,
            title: "New Tab".to_string(),
            url: "about:blank".to_string(),
            loading: false,
            progress: 0.0,
        }
    }
}

/// Manages a single tab process
pub struct TabProcess {
    pub info: TabInfo,
    process: Child,
    ipc: IpcChannel,
}

impl TabProcess {
    /// Spawn a new tab process
    pub fn spawn(socket_path: &str) -> Result<Self> {
        let tab_id = Uuid::new_v4();
        
        tracing::info!("Spawning new tab process with ID: {}", tab_id);

        // Get the path to the tab-process binary
        let exe_path = std::env::current_exe().context("Failed to get current exe path")?;
        let exe_dir = exe_path.parent().context("Failed to get exe directory")?;
        let tab_exe = exe_dir.join("tab-process");

        // Spawn the tab process (with --no-sandbox for now to avoid crashes)
        let process = Command::new(&tab_exe)
            .arg("--socket")
            .arg(socket_path)
            .arg("--tab-id")
            .arg(tab_id.to_string())
            .arg("--no-sandbox")  // TODO: Fix sandboxing code
            .spawn()
            .context("Failed to spawn tab process")?;

        tracing::debug!("Tab process spawned with PID: {}", process.id());

        // Connect to the tab process via Unix socket with retries
        let mut retries = 0;
        let max_retries = 50; // 5 seconds total (50 * 100ms)
        let stream = loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
            
            match UnixStream::connect(socket_path) {
                Ok(stream) => break stream,
                Err(e) => {
                    retries += 1;
                    if retries >= max_retries {
                        return Err(anyhow::anyhow!(
                            "Failed to connect to tab process socket after {} retries: {}",
                            max_retries, e
                        ));
                    }
                    tracing::debug!("Waiting for tab socket (attempt {}/{})", retries, max_retries);
                }
            }
        };

        let ipc = IpcChannel::new(stream)?;

        Ok(Self {
            info: TabInfo::new(tab_id),
            process,
            ipc,
        })
    }

    /// Send a command to the tab process
    pub fn send_command(&mut self, command: MainToTab) -> Result<()> {
        self.ipc.send(&command).context("Failed to send command to tab")
    }

    /// Try to receive a message from the tab process (non-blocking)
    pub fn try_recv_message(&mut self) -> Result<Option<TabToMain>> {
        self.ipc.try_recv().context("Failed to receive message from tab")
    }

    /// Process any pending messages from the tab
    pub fn process_messages(&mut self) -> Result<()> {
        while let Some(msg) = self.try_recv_message()? {
            match msg {
                TabToMain::UrlChanged { url } => {
                    tracing::debug!("Tab {} URL changed: {}", self.info.id, url);
                    self.info.url = url;
                }
                TabToMain::TitleChanged { title } => {
                    tracing::debug!("Tab {} title changed: {}", self.info.id, title);
                    self.info.title = title;
                }
                TabToMain::LoadProgress { progress } => {
                    self.info.progress = progress;
                    self.info.loading = progress < 1.0;
                }
                TabToMain::LoadStarted => {
                    self.info.loading = true;
                    self.info.progress = 0.0;
                }
                TabToMain::LoadFinished => {
                    self.info.loading = false;
                    self.info.progress = 1.0;
                }
                TabToMain::Error { message } => {
                    tracing::error!("Tab {} error: {}", self.info.id, message);
                }
                TabToMain::Ready { tab_id } => {
                    tracing::info!("Tab {} is ready", tab_id);
                }
                TabToMain::Pong => {
                    tracing::debug!("Tab {} responded to ping", self.info.id);
                }
                TabToMain::ShuttingDown => {
                    tracing::info!("Tab {} is shutting down", self.info.id);
                }
            }
        }
        Ok(())
    }

    /// Check if the tab process is still alive
    pub fn is_alive(&mut self) -> bool {
        match self.process.try_wait() {
            Ok(Some(_)) => false,
            Ok(None) => true,
            Err(_) => false,
        }
    }

    /// Shutdown the tab process gracefully
    pub fn shutdown(&mut self) -> Result<()> {
        tracing::info!("Shutting down tab {}", self.info.id);
        
        // Try to send shutdown command
        let _ = self.send_command(MainToTab::Shutdown);
        
        // Wait a bit for graceful shutdown
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Kill if still alive
        if self.is_alive() {
            let _ = self.process.kill();
        }
        
        let _ = self.process.wait();
        Ok(())
    }
}

impl Drop for TabProcess {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

/// Manages all tab processes
pub struct TabManager {
    tabs: HashMap<Uuid, TabProcess>,
    active_tab: Option<Uuid>,
    socket_counter: usize,
}

impl TabManager {
    pub fn new() -> Self {
        Self {
            tabs: HashMap::new(),
            active_tab: None,
            socket_counter: 0,
        }
    }

    /// Create a new tab
    pub fn create_tab(&mut self) -> Result<Uuid> {
        // Create a unique socket path for this tab
        self.socket_counter += 1;
        let socket_path = format!("/tmp/secure-browser-tab-{}.sock", self.socket_counter);
        
        // Remove old socket if it exists
        let _ = std::fs::remove_file(&socket_path);

        // Spawn the tab process
        let tab = TabProcess::spawn(&socket_path)?;
        let tab_id = tab.info.id;

        tracing::info!("Created tab: {}", tab_id);

        self.tabs.insert(tab_id, tab);
        
        // Set as active if it's the first tab
        if self.active_tab.is_none() {
            self.active_tab = Some(tab_id);
        }

        Ok(tab_id)
    }

    /// Close a tab
    pub fn close_tab(&mut self, tab_id: &Uuid) -> Result<()> {
        if let Some(mut tab) = self.tabs.remove(tab_id) {
            tracing::info!("Closing tab: {}", tab_id);
            tab.shutdown()?;

            // If this was the active tab, switch to another
            if self.active_tab == Some(*tab_id) {
                self.active_tab = self.tabs.keys().next().copied();
            }
        }
        Ok(())
    }

    /// Switch to a different tab
    pub fn set_active_tab(&mut self, tab_id: &Uuid) -> Result<()> {
        if self.tabs.contains_key(tab_id) {
            tracing::info!("Switching to tab: {}", tab_id);
            self.active_tab = Some(*tab_id);
            Ok(())
        } else {
            anyhow::bail!("Tab not found: {}", tab_id)
        }
    }

    /// Get the active tab ID
    pub fn get_active_tab(&self) -> Option<Uuid> {
        self.active_tab
    }

    /// Get information about a tab
    pub fn get_tab_info(&self, tab_id: &Uuid) -> Option<&TabInfo> {
        self.tabs.get(tab_id).map(|t| &t.info)
    }

    /// Get all tab IDs
    pub fn get_tab_ids(&self) -> Vec<Uuid> {
        self.tabs.keys().copied().collect()
    }

    /// Get all tab infos
    pub fn get_all_tabs(&self) -> Vec<TabInfo> {
        self.tabs.values().map(|t| t.info.clone()).collect()
    }

    /// Send a command to a specific tab
    pub fn send_to_tab(&mut self, tab_id: &Uuid, command: MainToTab) -> Result<()> {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            tab.send_command(command)
        } else {
            anyhow::bail!("Tab not found: {}", tab_id)
        }
    }

    /// Send a command to the active tab
    pub fn send_to_active_tab(&mut self, command: MainToTab) -> Result<()> {
        if let Some(tab_id) = self.active_tab {
            self.send_to_tab(&tab_id, command)
        } else {
            anyhow::bail!("No active tab")
        }
    }

    /// Process messages from all tabs
    pub fn process_all_messages(&mut self) -> Result<()> {
        for tab in self.tabs.values_mut() {
            tab.process_messages()?;
        }
        Ok(())
    }

    /// Navigate the active tab to a URL
    pub fn navigate(&mut self, url: String) -> Result<()> {
        self.send_to_active_tab(MainToTab::Navigate { url })
    }

    /// Reload the active tab
    pub fn reload(&mut self) -> Result<()> {
        self.send_to_active_tab(MainToTab::Reload)
    }

    /// Go back in the active tab
    pub fn go_back(&mut self) -> Result<()> {
        self.send_to_active_tab(MainToTab::GoBack)
    }

    /// Go forward in the active tab
    pub fn go_forward(&mut self) -> Result<()> {
        self.send_to_active_tab(MainToTab::GoForward)
    }

    /// Stop loading in the active tab
    pub fn stop(&mut self) -> Result<()> {
        self.send_to_active_tab(MainToTab::Stop)
    }

    /// Shutdown all tabs
    pub fn shutdown_all(&mut self) -> Result<()> {
        tracing::info!("Shutting down all tabs");
        let tab_ids: Vec<Uuid> = self.tabs.keys().copied().collect();
        for tab_id in tab_ids {
            self.close_tab(&tab_id)?;
        }
        Ok(())
    }
}

impl Drop for TabManager {
    fn drop(&mut self) {
        let _ = self.shutdown_all();
    }
}
