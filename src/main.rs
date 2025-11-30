mod ipc;
mod sandbox;
mod tab_manager;

use anyhow::Result;
use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label,
    Orientation, ScrolledWindow, 
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use tab_manager::TabManager;
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info"))
        )
        .init();

    tracing::info!("Starting Secure Browser");

    // Initialize GTK
    gtk::init()?;
    
    let app = Application::new(
        Some("com.secure-browser.main"),
        Default::default(),
    );

    app.connect_activate(build_ui);

    app.run();
    Ok(())
}

fn build_ui(app: &Application) {
    // Create tab manager
    let tab_manager = Arc::new(Mutex::new(TabManager::new()));

    // Create main window
    let window = ApplicationWindow::new(app);
    window.set_title("Secure Browser");
    window.set_default_size(1200, 800);

    // Create main vertical box
    let main_box = GtkBox::new(Orientation::Vertical, 0);

    // Create toolbar
    let toolbar = create_toolbar(tab_manager.clone());
    main_box.pack_start(&toolbar, false, false, 0);

    // Create tab bar
    let tab_bar_scroll = ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    tab_bar_scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
    tab_bar_scroll.set_size_request(-1, 40);
    
    let tab_bar = GtkBox::new(Orientation::Horizontal, 2);
    tab_bar.set_margin_start(5);
    tab_bar.set_margin_end(5);
    tab_bar.set_margin_top(5);
    tab_bar.set_margin_bottom(5);
    
    tab_bar_scroll.add(&tab_bar);
    main_box.pack_start(&tab_bar_scroll, false, false, 0);

    // Create status bar
    let status_bar = Label::new(Some("Ready"));
    status_bar.set_halign(gtk::Align::Start);
    status_bar.set_margin_start(10);
    status_bar.set_margin_end(10);
    status_bar.set_margin_top(5);
    status_bar.set_margin_bottom(5);
    main_box.pack_start(&status_bar, false, false, 0);

    window.add(&main_box);
    window.show_all();

    // Store references in Rc<RefCell<>> for shared mutable access
    let tab_bar = Rc::new(RefCell::new(tab_bar));
    let status_bar = Rc::new(RefCell::new(status_bar));

    // Create initial tab
    {
        let mut tm = tab_manager.lock().unwrap();
        if let Err(e) = tm.create_tab() {
            tracing::error!("Failed to create initial tab: {}", e);
            status_bar.borrow().set_text(&format!("Error: {}", e));
        }
    }

    // Set up periodic updates
    let tab_manager_clone = tab_manager.clone();
    let tab_bar_clone = tab_bar.clone();
    let status_bar_clone = status_bar.clone();
    
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        update_ui(
            &tab_manager_clone,
            &tab_bar_clone,
            &status_bar_clone,
        );
        glib::ControlFlow::Continue
    });

    // Handle window close
    let tab_manager_clone = tab_manager.clone();
    window.connect_destroy(move |_| {
        tracing::info!("Window closing, shutting down tabs");
        let mut tm = tab_manager_clone.lock().unwrap();
        let _ = tm.shutdown_all();
        gtk::main_quit();
    });
}

fn create_toolbar(tab_manager: Arc<Mutex<TabManager>>) -> GtkBox {
    let toolbar = GtkBox::new(Orientation::Horizontal, 5);
    toolbar.set_margin_start(5);
    toolbar.set_margin_end(5);
    toolbar.set_margin_top(5);
    toolbar.set_margin_bottom(5);

    // Back button
    let back_btn = Button::with_label("←");
    let tm = tab_manager.clone();
    back_btn.connect_clicked(move |_| {
        let mut tm = tm.lock().unwrap();
        if let Err(e) = tm.go_back() {
            tracing::error!("Failed to go back: {}", e);
        }
    });
    toolbar.pack_start(&back_btn, false, false, 0);

    // Forward button
    let forward_btn = Button::with_label("→");
    let tm = tab_manager.clone();
    forward_btn.connect_clicked(move |_| {
        let mut tm = tm.lock().unwrap();
        if let Err(e) = tm.go_forward() {
            tracing::error!("Failed to go forward: {}", e);
        }
    });
    toolbar.pack_start(&forward_btn, false, false, 0);

    // Reload button
    let reload_btn = Button::with_label("⟳");
    let tm = tab_manager.clone();
    reload_btn.connect_clicked(move |_| {
        let mut tm = tm.lock().unwrap();
        if let Err(e) = tm.reload() {
            tracing::error!("Failed to reload: {}", e);
        }
    });
    toolbar.pack_start(&reload_btn, false, false, 0);

    // Stop button
    let stop_btn = Button::with_label("×");
    let tm = tab_manager.clone();
    stop_btn.connect_clicked(move |_| {
        let mut tm = tm.lock().unwrap();
        if let Err(e) = tm.stop() {
            tracing::error!("Failed to stop: {}", e);
        }
    });
    toolbar.pack_start(&stop_btn, false, false, 0);

    // URL entry
    let url_entry = Entry::new();
    url_entry.set_hexpand(true);
    url_entry.set_placeholder_text(Some("Enter URL..."));
    
    let tm = tab_manager.clone();
    url_entry.connect_activate(move |entry| {
        let url = entry.text().to_string();
        if !url.is_empty() {
            let mut tm = tm.lock().unwrap();
            if let Err(e) = tm.navigate(url) {
                tracing::error!("Failed to navigate: {}", e);
            }
        }
    });
    toolbar.pack_start(&url_entry, true, true, 0);

    // New tab button
    let new_tab_btn = Button::with_label("+");
    let tm = tab_manager.clone();
    new_tab_btn.connect_clicked(move |_| {
        let mut tm = tm.lock().unwrap();
        if let Err(e) = tm.create_tab() {
            tracing::error!("Failed to create tab: {}", e);
        }
    });
    toolbar.pack_start(&new_tab_btn, false, false, 0);

    toolbar
}

fn update_ui(
    tab_manager: &Arc<Mutex<TabManager>>,
    tab_bar: &Rc<RefCell<GtkBox>>,
    status_bar: &Rc<RefCell<Label>>,
) {
    let mut tm = tab_manager.lock().unwrap();
    
    // Process messages from all tabs
    if let Err(e) = tm.process_all_messages() {
        tracing::error!("Failed to process messages: {}", e);
    }

    // Update tab bar
    let tabs = tm.get_all_tabs();
    let active_tab = tm.get_active_tab();
    
    // Clear existing tab buttons
    let tab_bar_ref = tab_bar.borrow();
    for child in tab_bar_ref.children() {
        tab_bar_ref.remove(&child);
    }

    // Add tab buttons
    for tab_info in tabs.iter() {
        let tab_button = GtkBox::new(Orientation::Horizontal, 5);
        tab_button.set_margin_start(2);
        tab_button.set_margin_end(2);
        
        // Style active tab differently
        if Some(tab_info.id) == active_tab {
            tab_button.style_context().add_class("suggested-action");
        }

        // Tab title
        let title = if tab_info.title.len() > 20 {
            format!("{}...", &tab_info.title[..20])
        } else {
            tab_info.title.clone()
        };
        
        let tab_label = Button::with_label(&title);
        let tab_id = tab_info.id;
        let tm_clone = tab_manager.clone();
        tab_label.connect_clicked(move |_| {
            let mut tm = tm_clone.lock().unwrap();
            if let Err(e) = tm.set_active_tab(&tab_id) {
                tracing::error!("Failed to switch tab: {}", e);
            }
        });
        tab_button.pack_start(&tab_label, false, false, 0);

        // Close button
        let close_btn = Button::with_label("×");
        close_btn.style_context().add_class("destructive-action");
        let tab_id = tab_info.id;
        let tm_clone = tab_manager.clone();
        close_btn.connect_clicked(move |_| {
            let mut tm = tm_clone.lock().unwrap();
            if let Err(e) = tm.close_tab(&tab_id) {
                tracing::error!("Failed to close tab: {}", e);
            }
        });
        tab_button.pack_start(&close_btn, false, false, 0);

        tab_bar_ref.pack_start(&tab_button, false, false, 0);
    }

    // Update status bar
    if let Some(active_id) = active_tab {
        if let Some(tab_info) = tm.get_tab_info(&active_id) {
            let status = if tab_info.loading {
                format!("Loading: {} ({:.0}%)", tab_info.url, tab_info.progress * 100.0)
            } else {
                format!("{}", tab_info.url)
            };
            status_bar.borrow().set_text(&status);
        }
    } else {
        status_bar.borrow().set_text("No tabs open");
    }
}
