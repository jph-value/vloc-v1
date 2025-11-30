// Process Manager Overlay Window
// Real-time monitoring of browser components and system status

use gtk::prelude::*;
use gtk::{Window, WindowType, WindowPosition, Orientation, ScrolledWindow};
use gtk::{Label, Box as GtkBox, Button, TreeView, ListStore, CellRendererText, TreeViewColumn};
use glib::{self, Type};
use std::rc::Rc;
use std::cell::RefCell;
use std::fs;
use crate::process_manager::{ProcessManager, HealthStatus, ComponentType};

// Format uptime into human-readable string
fn format_uptime(seconds: u64) -> String {
    if seconds == 0 {
        return "0s".to_string();
    }
    let hours = seconds / 3600;
    let mins = (seconds % 3600) / 60;
    let secs = seconds % 60;
    if hours > 0 {
        format!("{}h {}m {}s", hours, mins, secs)
    } else if mins > 0 {
        format!("{}m {}s", mins, secs)
    } else {
        format!("{}s", secs)
    }
}

pub fn show_process_overlay(process_manager: Rc<RefCell<ProcessManager>>) {
    // Scan for actual browser processes FIRST
    scan_and_update_processes(process_manager.clone());
    
    let overlay = Window::new(WindowType::Toplevel);
    overlay.set_title("Process Manager - vloc browser");
    overlay.set_default_size(900, 600);
    overlay.set_position(WindowPosition::Center);
    overlay.set_decorated(true);
    overlay.set_resizable(true);
    
    let main_box = GtkBox::new(Orientation::Vertical, 10);
    main_box.set_margin_start(15);
    main_box.set_margin_end(15);
    main_box.set_margin_top(15);
    main_box.set_margin_bottom(15);
    
    // Header
    let header_box = GtkBox::new(Orientation::Horizontal, 10);
    
    let title = Label::new(None);
    title.set_markup("<span size='x-large' weight='bold'>🔍 Process Manager</span>");
    title.set_halign(gtk::Align::Start);
    header_box.pack_start(&title, true, true, 0);
    
    // Health indicator
    let pm = process_manager.borrow();
    let health = pm.get_health_status();
    let health_indicator = Label::new(None);
    let health_markup = match health {
        HealthStatus::Healthy => "<span foreground='green' weight='bold'>● HEALTHY</span>",
        HealthStatus::Warning => "<span foreground='orange' weight='bold'>⚠ WARNING</span>",
        HealthStatus::Critical => "<span foreground='red' weight='bold'>🔴 CRITICAL</span>",
    };
    health_indicator.set_markup(health_markup);
    header_box.pack_start(&health_indicator, false, false, 0);
    drop(pm);
    
    main_box.pack_start(&header_box, false, false, 0);
    
    // Separator
    let separator1 = gtk::Separator::new(Orientation::Horizontal);
    main_box.pack_start(&separator1, false, false, 5);
    
    // System Metrics Panel
    let metrics_frame = gtk::Frame::new(Some("System Metrics"));
    let metrics_box = GtkBox::new(Orientation::Vertical, 8);
    metrics_box.set_margin_top(10);
    metrics_box.set_margin_bottom(10);
    metrics_box.set_margin_start(10);
    metrics_box.set_margin_end(10);
    
    let metrics_label = Label::new(None);
    metrics_label.set_halign(gtk::Align::Start);
    
    let pm = process_manager.borrow();
    let metrics = pm.get_metrics();
    let metrics_text = format!(
        "<b>Total CPU:</b> {:.1}%  |  <b>Total Memory:</b> {} MB  |  <b>Active Tabs:</b> {}  |  <b>Uptime:</b> {}\n\
         <b>Trackers Blocked:</b> {}  |  <b>Cookies Blocked:</b> {}  |  <b>Processes:</b> {}",
        metrics.total_cpu_usage,
        metrics.total_memory_mb,
        metrics.active_tabs,
        format_uptime(metrics.uptime_seconds),
        metrics.blocked_trackers,
        metrics.cookies_blocked,
        pm.get_all_processes().len()
    );
    metrics_label.set_markup(&metrics_text);
    drop(pm);
    
    metrics_box.pack_start(&metrics_label, false, false, 0);
    metrics_frame.add(&metrics_box);
    main_box.pack_start(&metrics_frame, false, false, 0);
    
    // Process List
    let processes_frame = gtk::Frame::new(Some("All Browser-Related System Processes (Live Scan)"));
    let processes_box = GtkBox::new(Orientation::Vertical, 5);
    processes_box.set_margin_top(5);
    processes_box.set_margin_bottom(5);
    
    // Add warning label for suspicious processes
    let warning_label = Label::new(None);
    warning_label.set_markup(
        "<span foreground='orange'><b>⚠ Note:</b></span> Processes marked with <span foreground='red'><b>⚠ UNKNOWN</b></span> may be unexpected. Expected processes: Main, WebKit-Web, WebKit-Network."
    );
    warning_label.set_line_wrap(true);
    warning_label.set_halign(gtk::Align::Start);
    warning_label.set_margin_start(5);
    warning_label.set_margin_end(5);
    warning_label.set_margin_bottom(8);
    processes_box.pack_start(&warning_label, false, false, 0);
    
    // Create TreeView for process list
    let scrolled = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scrolled.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    scrolled.set_min_content_height(300);
    
    // ListStore: PID, Name, Type, PPID, Threads, Memory, Cmdline, Status (Expected/Suspicious)
    let store = ListStore::new(&[
        Type::STRING,  // PID
        Type::STRING,  // Name
        Type::STRING,  // Type
        Type::STRING,  // PPID
        Type::STRING,  // Threads
        Type::STRING,  // Memory
        Type::STRING,  // Cmdline (truncated)
        Type::STRING,  // Status (✓ Expected / ⚠ Suspicious)
    ]);
    
    let tree = TreeView::with_model(&store);
    tree.set_headers_visible(true);
    
    // Add columns
    let columns = vec![
        ("PID", 0),
        ("Process Name", 1),
        ("Component", 2),
        ("Status", 3),
        ("CPU %", 4),
        ("Memory", 5),
        ("Uptime", 6),
    ];
    
    for (title, id) in columns {
        let column = TreeViewColumn::new();
        let cell = CellRendererText::new();
        TreeViewColumnExt::pack_start(&column, &cell, true);
        TreeViewColumnExt::add_attribute(&column, &cell, "text", id);
        column.set_title(title);
        column.set_resizable(true);
        column.set_sort_column_id(id);
        tree.append_column(&column);
    }
    
    // Get processes from process manager (already scanned)
    let pm = process_manager.borrow();
    let processes = pm.get_all_processes();
    let total_count = processes.len();
    
    // Count expected processes (Main, WebKit-Web, WebKit-Network)
    let expected_count = processes.iter().filter(|p| {
        matches!(p.component_type, ComponentType::MainProcess | ComponentType::WebView | ComponentType::NetworkManager)
    }).count();
    let suspicious_count = total_count - expected_count;
    drop(pm);
    
    // Add summary label
    let summary_label = Label::new(None);
    let summary_text = if suspicious_count > 0 {
        format!(
            "<b>Found {} processes:</b> {} expected, <span foreground='red'><b>{} SUSPICIOUS ⚠</b></span>",
            total_count, expected_count, suspicious_count
        )
    } else {
        format!(
            "<b>Found {} processes:</b> All expected ✓",
            total_count
        )
    };
    summary_label.set_markup(&summary_text);
    summary_label.set_halign(gtk::Align::Start);
    summary_label.set_margin_start(5);
    summary_label.set_margin_bottom(5);
    processes_box.pack_start(&summary_label, false, false, 0);
    
    // Fill tree with processes from manager
    let pm = process_manager.borrow();
    for process in pm.get_all_processes() {
        let (component_name, status_markup) = match process.component_type {
            ComponentType::MainProcess => ("Main", format!("<span foreground='green'>✓ Expected</span>")),
            ComponentType::WebView => ("WebKit-Web", format!("<span foreground='green'>✓ Expected</span>")),
            ComponentType::NetworkManager => ("WebKit-Network", format!("<span foreground='green'>✓ Expected</span>")),
            _ => ("Other", format!("<span foreground='red' weight='bold'>⚠ UNKNOWN</span>")),
        };
        
        store.insert_with_values(None, &[
            (0, &process.pid.to_string()),
            (1, &process.name),
            (2, &component_name),
            (3, &status_markup),
            (4, &format!("{:.1}%", process.cpu_usage)),
            (5, &format!("{} MB", process.memory_mb)),
            (6, &format_uptime(process.uptime_seconds)),
        ]);
    }
    drop(pm);
    
    scrolled.add(&tree);
    processes_box.pack_start(&scrolled, true, true, 0);
    processes_frame.add(&processes_box);
    main_box.pack_start(&processes_frame, true, true, 0);
    
    // Control buttons
    let button_box = GtkBox::new(Orientation::Horizontal, 10);
    button_box.set_halign(gtk::Align::End);
    
    let refresh_btn = Button::with_label("🔄 Refresh");
    let pm_clone = process_manager.clone();
    let metrics_label_clone = metrics_label.clone();
    let store_clone = store.clone();
    refresh_btn.connect_clicked(move |_| {
        // Refresh process data
        scan_and_update_processes(pm_clone.clone());
        
        // Update metrics display
        let pm = pm_clone.borrow();
        let metrics = pm.get_metrics();
        let metrics_text = format!(
            "<b>Total CPU:</b> {:.1}%  |  <b>Total Memory:</b> {} MB  |  <b>Active Tabs:</b> {}  |  <b>Uptime:</b> {}\n\
             <b>Trackers Blocked:</b> {}  |  <b>Cookies Blocked:</b> {}  |  <b>Processes:</b> {}",
            metrics.total_cpu_usage,
            metrics.total_memory_mb,
            metrics.active_tabs,
            format_uptime(metrics.uptime_seconds),
            metrics.blocked_trackers,
            metrics.cookies_blocked,
            pm.get_all_processes().len()
        );
        metrics_label_clone.set_markup(&metrics_text);
        
        // Update process list
        store_clone.clear();
        for process in pm.get_all_processes() {
            let status_text = match process.component_type {
                ComponentType::MainProcess => format!("Main\t{}", process.pid),
                ComponentType::WebView => format!("WebKit-Web\t{}", process.pid),
                ComponentType::NetworkManager => format!("WebKit-Network\t{}", process.pid),
                _ => format!("⚠ UNKNOWN\t{}", process.pid),
            };
            
            store_clone.insert_with_values(None, &[
                (0, &process.pid.to_string()),
                (1, &process.name),
                (2, &format!("{:?}", process.component_type)),
                (3, &status_text),
                (4, &format!("{:.1}", process.cpu_usage)),
                (5, &format!("{}", process.memory_mb)),
                (6, &format!("{}", format_uptime(process.uptime_seconds))),
            ]);
        }
        
        tracing::info!("Process list refreshed");
    });
    button_box.pack_start(&refresh_btn, false, false, 0);
    
    let auto_refresh_btn = gtk::ToggleButton::with_label("⏱ Auto-Refresh");
    auto_refresh_btn.set_active(false);
    button_box.pack_start(&auto_refresh_btn, false, false, 0);
    
    let close_btn = Button::with_label("Close");
    let overlay_clone = overlay.clone();
    close_btn.connect_clicked(move |_| {
        overlay_clone.close();
    });
    button_box.pack_start(&close_btn, false, false, 0);
    
    main_box.pack_start(&button_box, false, false, 0);
    
    // Note about technical documentation
    let separator2 = gtk::Separator::new(Orientation::Horizontal);
    main_box.pack_start(&separator2, false, false, 5);
    
    let docs_note = Label::new(None);
    docs_note.set_markup(
        "<i>💡 For technical documentation and integration details, see Settings → 📖 Technical Docs</i>"
    );
    docs_note.set_margin_top(10);
    docs_note.set_margin_bottom(10);
    main_box.pack_start(&docs_note, false, false, 0);
    
    overlay.add(&main_box);
    overlay.show_all();
    
    // Scan /proc for actual browser processes and update metrics
    scan_and_update_processes(process_manager.clone());
}

/// Scan /proc for actual browser processes and update metrics
fn scan_and_update_processes(process_manager: Rc<RefCell<ProcessManager>>) {
    let current_pid = std::process::id();
    let mut found_processes = Vec::new();
    
    // Scan /proc for browser-related processes
    if let Ok(entries) = fs::read_dir("/proc") {
        for entry in entries.flatten() {
            if let Ok(file_name) = entry.file_name().into_string() {
                if let Ok(pid) = file_name.parse::<u32>() {
                    // Read cmdline to identify browser processes
                    if let Ok(cmdline) = fs::read_to_string(format!("/proc/{}/cmdline", pid)) {
                        let cmd = cmdline.replace('\0', " ");
                        
                        if cmd.contains("secure-browser") || cmd.contains("WebKit") {
                            // Read stats for CPU/memory
                            let (cpu, mem) = read_process_stats(pid);
                            
                            // Determine component type
                            let comp_type = if cmd.contains("secure-browser") && pid == current_pid {
                                ComponentType::MainProcess
                            } else if cmd.contains("WebKitWebProcess") {
                                ComponentType::WebView
                            } else if cmd.contains("WebKitNetworkProcess") {
                                ComponentType::NetworkManager
                            } else {
                                ComponentType::Other
                            };
                            
                            found_processes.push((pid, cmd.split_whitespace().next().unwrap_or("unknown").to_string(), comp_type, cpu, mem));
                        }
                    }
                }
            }
        }
    }
    
    // Update process manager
    let mut pm = process_manager.borrow_mut();
    
    // Register/update found processes
    for (pid, name, comp_type, cpu, mem) in found_processes {
        pm.register_process(pid, name, comp_type);
        pm.update_process_metrics(pid, cpu, mem);
    }
    
    // Update overall metrics (assuming active tabs = WebView processes)
    let active_tabs = pm.get_all_processes().iter()
        .filter(|p| matches!(p.component_type, ComponentType::WebView))
        .count();
    pm.update_metrics(active_tabs);
}

/// Read CPU and memory stats for a process
fn read_process_stats(pid: u32) -> (f32, u64) {
    let mut cpu = 0.0;
    let mut mem_kb = 0u64;
    
    // Read memory from /proc/[pid]/status
    if let Ok(status) = fs::read_to_string(format!("/proc/{}/status", pid)) {
        for line in status.lines() {
            if line.starts_with("VmRSS:") {
                if let Some(kb_str) = line.split_whitespace().nth(1) {
                    mem_kb = kb_str.parse().unwrap_or(0);
                }
            }
        }
    }
    
    // Read CPU from /proc/[pid]/stat (simplified - just get a rough percentage)
    if let Ok(stat) = fs::read_to_string(format!("/proc/{}/stat", pid)) {
        let parts: Vec<&str> = stat.split_whitespace().collect();
        if parts.len() > 14 {
            let utime: u64 = parts[13].parse().unwrap_or(0);
            let stime: u64 = parts[14].parse().unwrap_or(0);
            // Very rough CPU estimate (would need uptime for accurate calculation)
            cpu = ((utime + stime) / 100) as f32 / 100.0;
            if cpu > 100.0 { cpu = 0.0; } // Reset if unreasonable
        }
    }
    
    (cpu, mem_kb / 1024) // Convert KB to MB
}
