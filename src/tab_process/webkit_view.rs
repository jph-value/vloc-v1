use anyhow::Result;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow};
use secure_browser::ipc::{IpcChannel, MainToTab, TabToMain};
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use webkit2gtk::{WebView, WebViewExt};

pub fn run(tab_id: Uuid, ipc: Arc<Mutex<IpcChannel>>) -> Result<()> {
    tracing::info!("Initializing WebKit view for tab {}", tab_id);

    // Create GTK application
    let app = Application::new(
        Some(&format!("com.secure-browser.tab.{}", tab_id)),
        Default::default(),
    );

    let ipc_clone = ipc.clone();
    let tab_id_clone = tab_id;

    app.connect_activate(move |app| {
        if let Err(e) = setup_webview(app, tab_id_clone, ipc_clone.clone()) {
            tracing::error!("Failed to setup webview: {}", e);
        }
    });

    // Send Ready message
    {
        let mut ipc_lock = ipc.lock().unwrap();
        if let Err(e) = ipc_lock.send(&TabToMain::Ready { tab_id }) {
            tracing::error!("Failed to send Ready message: {}", e);
        }
    }

    // Run the GTK main loop
    app.run_with_args(&Vec::<String>::new());

    Ok(())
}

fn setup_webview(
    app: &Application,
    tab_id: Uuid,
    ipc: Arc<Mutex<IpcChannel>>,
) -> Result<()> {
    // Create window
    let window = ApplicationWindow::new(app);
    window.set_title(&format!("Tab {}", tab_id));
    window.set_default_size(800, 600);

    // Create WebKit WebView
    let webview = WebView::new();

    // Connect load-changed signal
    {
        let ipc_clone = ipc.clone();
        webview.connect_load_changed(move |webview, load_event| {
            let mut ipc_lock = ipc_clone.lock().unwrap();
            
            match load_event {
                webkit2gtk::LoadEvent::Started => {
                    let _ = ipc_lock.send(&TabToMain::LoadStarted);
                }
                webkit2gtk::LoadEvent::Committed => {
                    // URL has changed
                    if let Some(uri) = webview.uri() {
                        let _ = ipc_lock.send(&TabToMain::UrlChanged {
                            url: uri.to_string(),
                        });
                    }
                }
                webkit2gtk::LoadEvent::Finished => {
                    let _ = ipc_lock.send(&TabToMain::LoadFinished);
                    
                    // Send title
                    if let Some(title) = webview.title() {
                        let _ = ipc_lock.send(&TabToMain::TitleChanged {
                            title: title.to_string(),
                        });
                    }
                }
                _ => {}
            }
        });
    }

    // Connect estimated-load-progress signal
    {
        let ipc_clone = ipc.clone();
        webview.connect_estimated_load_progress_notify(move |webview| {
            let progress = webview.estimated_load_progress();
            let mut ipc_lock = ipc_clone.lock().unwrap();
            let _ = ipc_lock.send(&TabToMain::LoadProgress { progress });
        });
    }

    // Connect title-changed signal
    {
        let ipc_clone = ipc.clone();
        webview.connect_title_notify(move |webview| {
            if let Some(title) = webview.title() {
                let mut ipc_lock = ipc_clone.lock().unwrap();
                let _ = ipc_lock.send(&TabToMain::TitleChanged {
                    title: title.to_string(),
                });
            }
        });
    }

    // Add webview to window
    window.add(&webview);

    // Show window
    window.show_all();

    // Set up IPC message handler
    let webview_clone = webview.clone();
    let ipc_clone = ipc.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
        // Process IPC messages
        let mut ipc_lock = ipc_clone.lock().unwrap();
        
        match ipc_lock.try_recv::<MainToTab>() {
            Ok(Some(msg)) => {
                handle_command(&webview_clone, msg);
            }
            Ok(None) => {
                // No message available
            }
            Err(e) => {
                tracing::error!("IPC error: {}", e);
                return glib::ControlFlow::Break;
            }
        }
        
        glib::ControlFlow::Continue
    });

    Ok(())
}

fn handle_command(webview: &WebView, command: MainToTab) {
    match command {
        MainToTab::Navigate { url } => {
            tracing::info!("Navigating to: {}", url);
            
            // Add https:// if no scheme provided
            let url = if !url.contains("://") && !url.starts_with("about:") {
                format!("https://{}", url)
            } else {
                url
            };
            
            webview.load_uri(&url);
        }
        MainToTab::Reload => {
            tracing::info!("Reloading page");
            webview.reload();
        }
        MainToTab::GoBack => {
            if webview.can_go_back() {
                tracing::info!("Going back");
                webview.go_back();
            }
        }
        MainToTab::GoForward => {
            if webview.can_go_forward() {
                tracing::info!("Going forward");
                webview.go_forward();
            }
        }
        MainToTab::Stop => {
            tracing::info!("Stopping load");
            webview.stop_loading();
        }
        MainToTab::Shutdown => {
            tracing::info!("Shutting down");
            if let Some(window) = webview.toplevel().and_then(|w| w.downcast::<ApplicationWindow>().ok()) {
                window.close();
            }
        }
        MainToTab::Ping => {
            tracing::debug!("Received ping");
        }
    }
}
