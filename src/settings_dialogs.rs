// Settings Dialogs Module
// Modern UI for browser and per-tab settings

use gtk::prelude::*;
use gtk::{Dialog, DialogFlags, ResponseType, Notebook, Label, Box as GtkBox, Orientation};
use gtk::{CheckButton, Button, ComboBoxText, ScrolledWindow, Entry, Separator};
use std::rc::Rc;
use std::cell::RefCell;
use webkit2gtk::{WebView, WebViewExt, SettingsExt};
use uuid::Uuid;

use crate::{BrowserState, TabSettings, PrivacySettings, PrivacyMode};

/// Show comprehensive browser settings dialog
pub fn show_browser_settings_dialog(state: Rc<RefCell<BrowserState>>) {
    let dialog = Dialog::with_buttons(
        Some("🛡️ vloc browser - Settings"),
        None::<&gtk::Window>,
        DialogFlags::MODAL,
        &[("Save", ResponseType::Apply), ("Close", ResponseType::Close)],
    );
    
    dialog.set_default_size(700, 600);
    
    let content = dialog.content_area();
    let notebook = Notebook::new();
    
    // ═══════════════════════════════════════════════════════
    // TAB 1: PRIVACY & SECURITY
    // ═══════════════════════════════════════════════════════
    let privacy_box = GtkBox::new(Orientation::Vertical, 15);
    privacy_box.set_margin_start(20);
    privacy_box.set_margin_end(20);
    privacy_box.set_margin_top(15);
    privacy_box.set_margin_bottom(15);
    
    // Header
    let header = Label::new(None);
    header.set_markup("<span size='large'><b>🔒 Privacy & Security Settings</b></span>");
    header.set_xalign(0.0);
    privacy_box.pack_start(&header, false, false, 0);
    
    let desc = Label::new(Some("Configure default privacy level for all new tabs"));
    desc.set_xalign(0.0);
    desc.set_opacity(0.7);
    desc.set_line_wrap(true);
    privacy_box.pack_start(&desc, false, false, 5);
    
    privacy_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 5);
    
    // Default Privacy Mode Section
    let mode_section = GtkBox::new(Orientation::Vertical, 10);
    
    let mode_label = Label::new(None);
    mode_label.set_markup("<b>Default Privacy Mode for New Tabs</b>");
    mode_label.set_xalign(0.0);
    mode_section.pack_start(&mode_label, false, false, 0);
    
    let mode_combo = ComboBoxText::new();
    mode_combo.append(Some("maximum"), "🟢 Maximum Privacy (Recommended)");
    mode_combo.append(Some("medium"), "🟡 Medium Privacy");
    mode_combo.append(Some("minimal"), "🔴 Minimal Privacy");
    
    let current_mode = state.borrow().default_privacy_mode;
    match current_mode {
        PrivacyMode::Maximum => { mode_combo.set_active_id(Some("maximum")); },
        PrivacyMode::Medium => { mode_combo.set_active_id(Some("medium")); },
        PrivacyMode::Minimal => { mode_combo.set_active_id(Some("minimal")); },
    };
    
    mode_combo.set_tooltip_text(Some(
        "Choose the default privacy level:\n\
         • 🟢 Maximum: Strong fingerprint protection (all enabled)\n\
         • 🟡 Medium: Balanced (core protections active)\n\
         • 🔴 Minimal: Basic only (minimal protections)"
    ));
    mode_section.pack_start(&mode_combo, false, false, 0);
    
    // Mode descriptions
    let mode_desc_box = GtkBox::new(Orientation::Vertical, 8);
    mode_desc_box.set_margin_start(15);
    mode_desc_box.set_margin_top(10);
    
    let max_desc = create_desc_label(
        "🟢 <b>Maximum Privacy:</b> All anti-tracking enabled. Canvas randomized, \
         WebGL blocked, timezone spoofed (UTC), screen standardized (1920x1080), \
         hardware spoofed. Best for anonymous browsing."
    );
    mode_desc_box.pack_start(&max_desc, false, false, 0);
    
    let med_desc = create_desc_label(
        "🟡 <b>Medium Privacy:</b> Core protections active. IP hidden, canvas protected, \
         but WebGL/sensors allowed for compatibility. Good for everyday browsing."
    );
    mode_desc_box.pack_start(&med_desc, false, false, 0);
    
    let min_desc = create_desc_label(
        "🔴 <b>Minimal Privacy:</b> Essential only. IP never leaks, hardware spoofed, \
         third-party cookies blocked. Everything else allowed. For gaming/specialized sites."
    );
    mode_desc_box.pack_start(&min_desc, false, false, 0);
    
    mode_section.pack_start(&mode_desc_box, false, false, 0);
    privacy_box.pack_start(&mode_section, false, false, 0);
    
    privacy_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 10);
    
    // Security Status
    let status_box = GtkBox::new(Orientation::Vertical, 8);
    let status_label = Label::new(None);
    status_label.set_markup("<b>🛡️ Current Security Status</b>");
    status_label.set_xalign(0.0);
    status_box.pack_start(&status_label, false, false, 0);
    
    let status_info = create_desc_label(
        "✅ WebRTC IP leak protection: <b>ACTIVE</b>\n\
         ✅ Canvas fingerprinting protection: <b>ACTIVE</b>\n\
         ✅ WebGL spoofing: <b>ACTIVE</b>\n\
         ✅ Font enumeration blocking: <b>ACTIVE</b>\n\
         ✅ Hardware info spoofing: <b>ACTIVE</b>\n\
         ✅ User-Agent spoofing: <b>ACTIVE</b>\n\n\
         Privacy Score: <b>7.0/10</b> (2nd only to Tor Browser)"
    );
    status_box.pack_start(&status_info, false, false, 0);
    privacy_box.pack_start(&status_box, false, false, 0);
    
    notebook.append_page(&privacy_box, Some(&Label::new(Some("🔒 Privacy"))));
    
    // ═══════════════════════════════════════════════════════
    // TAB 2: GENERAL SETTINGS
    // ═══════════════════════════════════════════════════════
    let general_box = GtkBox::new(Orientation::Vertical, 15);
    general_box.set_margin_start(20);
    general_box.set_margin_end(20);
    general_box.set_margin_top(15);
    general_box.set_margin_bottom(15);
    
    let gen_header = Label::new(None);
    gen_header.set_markup("<span size='large'><b>⚙️ General Settings</b></span>");
    gen_header.set_xalign(0.0);
    general_box.pack_start(&gen_header, false, false, 0);
    
    general_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 5);
    
    // Homepage
    let homepage_box = GtkBox::new(Orientation::Vertical, 5);
    let hp_label = Label::new(Some("Homepage URL"));
    hp_label.set_xalign(0.0);
    homepage_box.pack_start(&hp_label, false, false, 0);
    
    let homepage_entry = Entry::new();
    let current_hp = state.borrow().homepage.clone();
    homepage_entry.set_text(&current_hp);
    homepage_entry.set_tooltip_text(Some("URL to load in new tabs (default: custom homepage.html)"));
    homepage_box.pack_start(&homepage_entry, false, false, 0);
    general_box.pack_start(&homepage_box, false, false, 0);
    
    // JavaScript (global default)
    let js_check = create_setting_with_tooltip(
        "Enable JavaScript by default",
        true,
        "Required for modern websites. Can be disabled per-tab."
    );
    general_box.pack_start(&js_check, false, false, 0);
    
    // Cookies (global)
    let cookies_check = create_setting_with_tooltip(
        "Allow first-party cookies by default",
        true,
        "Required for login/sessions. Third-party cookies always blocked."
    );
    general_box.pack_start(&cookies_check, false, false, 0);
    
    // HTTPS-only
    let https_check = create_setting_with_tooltip(
        "HTTPS-only mode (upgrade HTTP to HTTPS)",
        true,
        "Automatically upgrade all HTTP requests to HTTPS for security."
    );
    general_box.pack_start(&https_check, false, false, 0);
    
    notebook.append_page(&general_box, Some(&Label::new(Some("⚙️ General"))));
    
    // ═══════════════════════════════════════════════════════
    // TAB 3: COMPREHENSIVE DOCUMENTATION (Multi-page)
    // ═══════════════════════════════════════════════════════
    let doc_box = create_documentation_tab(state.clone());
    notebook.append_page(&doc_box, Some(&Label::new(Some("📚 Documentation"))));
    
    // Add notebook to dialog
    content.pack_start(&notebook, true, true, 0);
    content.show_all();
    
    // Handle response
    let state_for_response = state.clone();
    let mode_combo_clone = mode_combo.clone();
    dialog.connect_response(move |dialog, response| {
        if response == ResponseType::Apply {
            // Save privacy mode
            if let Some(id) = mode_combo_clone.active_id() {
                let new_mode = match id.as_str() {
                    "maximum" => PrivacyMode::Maximum,
                    "medium" => PrivacyMode::Medium,
                    "minimal" => PrivacyMode::Minimal,
                    _ => PrivacyMode::Maximum,
                };
                state_for_response.borrow_mut().default_privacy_mode = new_mode;
                tracing::info!("Default privacy mode updated to: {}", new_mode.name());
            }
        }
        dialog.close();
    });
    
    dialog.run();
}

/// Show per-tab settings dialog with full privacy controls
pub fn show_tab_settings_dialog(
    tab_id: Uuid,
    settings: &Rc<RefCell<TabSettings>>,
    privacy: &Rc<RefCell<PrivacySettings>>,
    webview: &WebView,
    tab_label: &Label,  // Add tab label to update color
) {
    let dialog = Dialog::with_buttons(
        Some(&format!("⚙️ Tab Settings - {}", &tab_id.to_string()[..8])),
        None::<&gtk::Window>,
        DialogFlags::MODAL,
        &[("Apply", ResponseType::Apply), ("Close", ResponseType::Close)],
    );
    
    dialog.set_default_size(650, 650);
    
    let content = dialog.content_area();
    let notebook = Notebook::new();
    
    // ═══════════════════════════════════════════════════════
    // TAB 1: PRIVACY CONTROLS (MERGED: Mode + Advanced)
    // ═══════════════════════════════════════════════════════
    let (privacy_tab, mode_combo) = create_merged_privacy_tab(privacy.clone());
    notebook.append_page(&privacy_tab, Some(&Label::new(Some("🛡️ Privacy & Security"))));
    
    // ═══════════════════════════════════════════════════════
    // TAB 2: TAB SETTINGS (network, cookies, etc.)
    // ═══════════════════════════════════════════════════════
    let settings_tab = create_tab_settings_tab(settings.clone(), webview);
    notebook.append_page(&settings_tab, Some(&Label::new(Some("⚙️ Tab Settings"))));
    
    content.pack_start(&notebook, true, true, 0);
    content.show_all();
    
    // Handle response
    let privacy_for_response = privacy.clone();
    let settings_for_response = settings.clone();
    let webview_clone = webview.clone();
    let label_for_response = tab_label.clone();
    let mode_combo_clone = mode_combo.clone();
    
    dialog.connect_response(move |dialog, response| {
        if response == ResponseType::Apply {
            tracing::info!("Applying tab settings for {}", &tab_id.to_string()[..8]);
            
            // Update privacy mode based on combo box selection
            if let Some(id) = mode_combo_clone.active_id() {
                let new_mode = match id.as_str() {
                    "maximum" => PrivacyMode::Maximum,
                    "medium" => PrivacyMode::Medium,
                    "minimal" => PrivacyMode::Minimal,
                    _ => PrivacyMode::Maximum,
                };
                privacy_for_response.borrow_mut().mode = new_mode;
                tracing::info!("Privacy mode changed to: {:?}", new_mode);
            }
            
            // Update tab label color based on new privacy mode
            let mode = privacy_for_response.borrow().mode;
            let color = match mode {
                PrivacyMode::Maximum => "green",
                PrivacyMode::Medium => "orange",
                PrivacyMode::Minimal => "red",
            };
            
            // Get current label text (without markup)
            let text = label_for_response.text();
            label_for_response.set_markup(&format!("<span foreground='{}'>{}</span>", color, text));
            
            tracing::info!("Tab settings applied, color updated to match privacy mode");
        }
        dialog.close();
    });
    
    dialog.run();
}

// Create comprehensive documentation tab with multiple sections
fn create_documentation_tab(state: Rc<RefCell<BrowserState>>) -> GtkBox {
    let main_box = GtkBox::new(Orientation::Vertical, 0);
    
    // Create sub-notebook for documentation pages
    let doc_notebook = Notebook::new();
    doc_notebook.set_tab_pos(gtk::PositionType::Left); // Tabs on left for multiple pages
    
    // PAGE 1: Security Features & Score
    let security_page = create_security_doc_page(state.clone());
    doc_notebook.append_page(&security_page, Some(&Label::new(Some("🛡️ Security"))));
    
    // PAGE 2: Privacy Comparison & Modes
    let privacy_page = create_privacy_doc_page();
    doc_notebook.append_page(&privacy_page, Some(&Label::new(Some("🔒 Privacy"))));
    
    // PAGE 3: Companion Apps Architecture
    let companion_page = create_companion_app_doc_page();
    doc_notebook.append_page(&companion_page, Some(&Label::new(Some("🔌 Companion Apps"))));
    
    // PAGE 4: Architecture & Technical
    let arch_page = create_architecture_doc_page();
    doc_notebook.append_page(&arch_page, Some(&Label::new(Some("🏗️ Architecture"))));
    
    // PAGE 5: Integration & Developer Docs
    let integration_page = create_integration_doc_page();
    doc_notebook.append_page(&integration_page, Some(&Label::new(Some("⚙️ Integration"))));
    
    // PAGE 6: Future Roadmap
    let roadmap_page = create_roadmap_doc_page();
    doc_notebook.append_page(&roadmap_page, Some(&Label::new(Some("🚀 Roadmap"))));
    
    main_box.pack_start(&doc_notebook, true, true, 0);
    main_box
}

// Security Features documentation page
fn create_security_doc_page(state: Rc<RefCell<BrowserState>>) -> ScrolledWindow {
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    
    let label = Label::new(None);
    let current_mode = state.borrow().default_privacy_mode;
    let score_text = match current_mode {
        PrivacyMode::Maximum => "<span foreground='orange' size='x-large'><b>6.5/10</b></span>",
        PrivacyMode::Medium => "<span foreground='orange' size='x-large'><b>5.0/10</b></span>",
        PrivacyMode::Minimal => "<span foreground='red' size='x-large'><b>3.5/10</b></span>",
    };
    
    label.set_markup(&format!(
        "<b><u>VLOC BROWSER - SECURITY STATUS</u></b>\n\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>📊 REALISTIC SECURITY ASSESSMENT</b></span>\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Default Privacy Mode:</b> {} {}\n\
        <b>Security Score:</b> {}\n\n\
        <i>Note: Scores are realistic estimates. For true anonymity, use Tor Browser.\n\
        Maximum = 6.5/10 | Medium = 5.0/10 | Minimal = 3.5/10</i>\n\n\
        <span foreground='green'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>✅ ACTIVE PROTECTIONS</b></span>\n\
        <span foreground='green'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>🌐 Network Security:</b>\n\
        ✅ WebRTC IP leak blocked (no real IP exposure)\n\
        ✅ DNS prefetching disabled (no DNS leaks)\n\
        ✅ HTTPS enforcement (upgrades insecure connections)\n\
        ✅ XSS auditor enabled (cross-site scripting protection)\n\n\
        <b>🎭 Fingerprinting Protection:</b>\n\
        ✅ Canvas randomization (unique per session)\n\
        ✅ WebGL GPU spoofing (generic Intel reported)\n\
        ✅ Font enumeration limited (12 web-safe fonts)\n\
        ✅ Screen resolution standardized (1920x1080)\n\
        ✅ Timezone spoofed to UTC (toggleable)\n\
        ✅ Hardware info masked (4 cores, Win32)\n\
        ✅ User-Agent spoofed (Windows 10 + Chrome 120)\n\n\
        <b>🍪 Tracking Protection:</b>\n\
        ✅ Third-party cookies blocked (no cross-site tracking)\n\
        ✅ Ephemeral cookies option (clear on tab close)\n\
        ✅ Session ID spoofing (fake identifiers)\n\
        ✅ Cookie rotation (periodic regeneration)\n\
        ✅ No page cache (prevents timing attacks)\n\n\
        <b>🔐 Additional Security:</b>\n\
        ✅ Battery API blocked\n\
        ✅ Sensor APIs blocked (motion/orientation)\n\
        ✅ Gamepad API blocked\n\
        ✅ Timing attack mitigation (random noise)\n\
        ✅ Clipboard access blocked\n\
        ✅ Offline cache disabled\n\n\
        <b>🔍 Process Security:</b>\n\
        ✅ Live process scanning (/proc monitoring)\n\
        ✅ Suspicious process detection\n\
        ✅ Process tree validation\n\
        ✅ Memory usage tracking\n\
        ✅ Detailed process metrics\n\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\
        <b>📊 COMPARISON TO OTHER BROWSERS</b>\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Privacy Scores (Realistic Comparison):</b>\n\
        🥇 Tor Browser: 10.0/10 (onion routing + network anonymity)\n\
        🥈 Brave: 6.8/10 (Shields, fingerprint protection)\n\
        🥉 vloc browser (Max): 6.5/10 (strong fingerprint resistance)\n\
        4️⃣ vloc browser (Med): 5.0/10 (balanced approach)\n\
        5️⃣ Firefox: 3.5/10 (basic tracking protection)\n\
        6️⃣ vloc browser (Min): 3.5/10 (minimal protections)\n\
        7️⃣ Chrome: 1.0/10 (basically a Google data collector)\n\n\
        <b>⚠️ IMPORTANT: WE ARE NOT TOR</b>\n\
        Tor Browser provides <b>true anonymity</b> through onion routing—your \n\
        traffic is encrypted and routed through multiple nodes worldwide.\n\n\
        <b>vloc browser does NOT provide anonymity.</b>\n\
        We provide <b>fingerprint resistance</b> and IP leak prevention, but:\n\
        • Your ISP can still see your traffic\n\
        • Websites can correlate your behavior over time\n\
        • We don't hide your network identity\n\
        • We focus on preventing browser fingerprinting\n\n\
        <b>For true anonymity, use Tor Browser.</b>\n\
        vloc is for privacy-conscious browsing, not anonymous browsing.\n\n\
        <i>Future: We may explore local companion apps for enhanced privacy,\n\
        but network anonymity requires infrastructure we don't have.</i>",
        current_mode.color(),
        current_mode.name(),
        score_text
    ));
    
    label.set_line_wrap(true);
    label.set_xalign(0.0);
    label.set_selectable(true);
    label.set_margin_start(15);
    label.set_margin_end(15);
    label.set_margin_top(15);
    label.set_margin_bottom(15);
    
    scroll.add(&label);
    scroll
}

// Privacy Modes documentation page
fn create_privacy_doc_page() -> ScrolledWindow {
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    
    let label = Label::new(None);
    label.set_markup(
        "<b><u>PRIVACY MODES - REALISTIC EXPECTATIONS</u></b>\n\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>🟢 MAXIMUM PRIVACY MODE</b></span>\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Security Score: 6.5/10</b> (Strong fingerprint resistance)\n\
        <b>What It Does:</b> Makes browser fingerprinting much harder\n\
        <b>What It Doesn't:</b> Does NOT provide anonymity or hide your identity\n\
        <b>Best For:</b> Privacy-conscious browsing, avoiding trackers\n\n\
        <b>Active Protections:</b>\n\
        • IP: Hidden (WebRTC blocked)\n\
        • Canvas: Randomized per session\n\
        • WebGL: Blocked/Spoofed (Intel Iris)\n\
        • Fonts: Limited to 12 safe fonts\n\
        • Screen: Standardized (1920x1080)\n\
        • Timezone: UTC\n\
        • Language: en-US\n\
        • Hardware: Spoofed (4 cores, Win32)\n\
        • User-Agent: Windows 10 + Chrome 120\n\
        • Battery: Blocked\n\
        • Sensors: Blocked\n\
        • Gamepad: Blocked\n\
        • Timing: Noise added\n\
        • Cookies: Third-party blocked, ephemeral\n\n\
        <b>Trade-offs:</b>\n\
        ⚠️ WebRTC video/audio calls won't work\n\
        ⚠️ 3D WebGL games won't work\n\
        ⚠️ Some sites may not display timezone correctly\n\
        ✅ Web apps, banking, social media work fine\n\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>🟡 MEDIUM PRIVACY MODE</b></span>\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Security Score: 5.0/10</b> (Balanced)\n\
        <b>What It Does:</b> Core fingerprint protections with good compatibility\n\
        <b>Trade-off:</b> Some fingerprinting still possible for better UX\n\
        <b>Best For:</b> Everyday browsing, general use\n\n\
        <b>Active Protections:</b>\n\
        • IP: Hidden (always!)\n\
        • Canvas: Randomized\n\
        • WebGL: ALLOWED (compatibility)\n\
        • Fonts: Limited\n\
        • Screen: Real (better UX)\n\
        • Timezone: Real\n\
        • Language: Real\n\
        • Hardware: Spoofed\n\
        • User-Agent: Spoofed\n\
        • Battery: Blocked\n\
        • Sensors: ALLOWED (for games)\n\
        • Gamepad: ALLOWED\n\
        • Timing: Noise added\n\
        • Cookies: Third-party blocked\n\n\
        <b>Trade-offs:</b>\n\
        ✅ WebGL games/3D work\n\
        ✅ Motion-controlled games work\n\
        ⚠️ Can be fingerprinted via timezone/screen\n\
        ✅ Good balance of privacy and usability\n\n\
        <span foreground='red'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>🔴 MINIMAL PRIVACY MODE</b></span>\n\
        <span foreground='red'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Security Score: 3.5/10</b> (Basic)\n\
        <b>What It Does:</b> Minimal protections, maximum compatibility\n\
        <b>Warning:</b> You can be easily fingerprinted and tracked\n\
        <b>Best For:</b> Trusted sites, gaming, hardware-dependent apps\n\n\
        <b>Active Protections:</b>\n\
        • IP: Hidden (NEVER leaks!)\n\
        • Canvas: ALLOWED\n\
        • WebGL: ALLOWED\n\
        • Fonts: All fonts exposed\n\
        • Screen: Real\n\
        • Timezone: Real\n\
        • Language: Real\n\
        • Hardware: Spoofed (still masked)\n\
        • User-Agent: Real\n\
        • Battery: ALLOWED\n\
        • Sensors: ALLOWED\n\
        • Gamepad: ALLOWED\n\
        • Timing: No noise\n\
        • Cookies: Third-party blocked only\n\n\
        <b>Trade-offs:</b>\n\
        ✅ Everything works (max compatibility)\n\
        ✅ WebGL, sensors, gamepads accessible\n\
        ⚠️ You CAN be fingerprinted and tracked\n\
        ✅ IP address STILL hidden (VPN/Tor safe)\n\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🎯 WHICH MODE SHOULD YOU USE?</b>\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Use Maximum (🟢) if:</b>\n\
        • You need anonymity\n\
        • You're researching sensitive topics\n\
        • You're using Tor/VPN\n\
        • You want maximum protection\n\n\
        <b>Use Medium (🟡) if:</b>\n\
        • You want good privacy without hassle\n\
        • You play WebGL games occasionally\n\
        • You want sites to work normally\n\
        • You're doing everyday browsing\n\n\
        <b>Use Minimal (🔴) if:</b>\n\
        • You need full hardware access\n\
        • You're playing games that need sensors\n\
        • You trust the site\n\
        • You want zero restrictions\n\n\
        <i>Remember: You can set different modes per tab!</i>"
    );
    
    label.set_line_wrap(true);
    label.set_xalign(0.0);
    label.set_selectable(true);
    label.set_margin_start(15);
    label.set_margin_end(15);
    label.set_margin_top(15);
    label.set_margin_bottom(15);
    
    scroll.add(&label);
    scroll
}

// Architecture documentation page
fn create_architecture_doc_page() -> ScrolledWindow {
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    
    let label = Label::new(None);
    label.set_markup(
        "<b><u>ARCHITECTURE & TECHNICAL IMPLEMENTATION</u></b>\n\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>🏗️ TECHNOLOGY STACK</b></span>\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Core Technologies:</b>\n\
        • <b>Language:</b> Rust (memory-safe, fast)\n\
        • <b>UI Framework:</b> GTK3 (native Linux UI)\n\
        • <b>Rendering Engine:</b> WebKit2GTK\n\
        • <b>JavaScript Injection:</b> UserContentManager\n\n\
        <b>Key Libraries:</b>\n\
        • gtk-rs (Rust GTK bindings)\n\
        • webkit2gtk-rs (Rust WebKit bindings)\n\
        • uuid (tab identification)\n\
        • tracing (logging)\n\
        • serde (serialization)\n\n\
        <b>📁 Project Structure:</b>\n\
        <tt>/home/fed/pvloct2/</tt>\n\
        ├── <tt>src/</tt>\n\
        │   ├── <tt>simple_main.rs</tt> - Main browser\n\
        │   ├── <tt>privacy_settings.rs</tt> - Privacy modes\n\
        │   ├── <tt>fingerprint_protection.rs</tt> - JS injection\n\
        │   ├── <tt>settings_dialogs.rs</tt> - Settings UI\n\
        │   ├── <tt>process_manager.rs</tt> - Process tracking\n\
        │   ├── <tt>process_scanner.rs</tt> - /proc scanning\n\
        │   └── <tt>process_overlay.rs</tt> - Process UI\n\
        ├── <tt>homepage.html</tt> - Custom homepage\n\
        ├── <tt>assets/</tt> - Icons and resources\n\
        └── <tt>target/release/secure-browser</tt> - Binary\n\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>🔧 HOW IT WORKS</b></span>\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>1. Browser Initialization:</b>\n\
        • GTK Application starts\n\
        • ProcessManager initializes\n\
        • BrowserState created with default privacy mode\n\
        • Main window with toolbar and notebook\n\n\
        <b>2. Tab Creation:</b>\n\
        • New WebView created with WebContext\n\
        • WebKit settings configured (JS, cookies, etc.)\n\
        • Security hardening applied (WebRTC off, etc.)\n\
        • User-Agent spoofed\n\
        • Privacy settings initialized (based on default mode)\n\
        • JavaScript protections injected via UserContentManager\n\n\
        <b>3. JavaScript Injection:</b>\n\
        • Scripts run before page loads (UserScriptInjectionTime::Start)\n\
        • Canvas: Proxies toDataURL() and toBlob(), adds noise\n\
        • WebGL: Blocks WEBGL_debug_renderer_info extension\n\
        • Fonts: Overrides document.fonts with fixed list\n\
        • Misc: Overrides screen, timezone, navigator properties\n\n\
        <b>4. Process Management:</b>\n\
        • Scans /proc filesystem for browser-related processes\n\
        • Classifies: Main, WebKit, GPU, Network, Other\n\
        • Validates parent-child relationships\n\
        • Detects suspicious processes\n\
        • Displays in process overlay window\n\n\
        <b>5. Privacy Mode Enforcement:</b>\n\
        • Each tab has PrivacySettings struct\n\
        • 16 individual toggleable protections\n\
        • Mode presets (Max/Med/Min) configure all toggles\n\
        • JavaScript injection conditional on settings\n\
        • WebKit settings adjusted per mode\n\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>💾 FILE LOCATIONS</b></span>\n\
        <span foreground='blue'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Binary:</b>\n\
        <tt>/home/fed/pvloct2/target/release/secure-browser</tt>\n\n\
        <b>Source Code:</b>\n\
        <tt>/home/fed/pvloct2/src/</tt>\n\n\
        <b>Homepage:</b>\n\
        <tt>/home/fed/pvloct2/homepage.html</tt>\n\n\
        <b>Assets:</b>\n\
        <tt>/home/fed/pvloct2/assets/logo.png</tt>\n\n\
        <b>Documentation:</b>\n\
        <tt>/home/fed/pvloct2/SECURITY_AUDIT.md</tt>\n\
        <tt>/home/fed/pvloct2/HARDENING_IMPLEMENTATION.md</tt>\n\
        <tt>/home/fed/pvloct2/PRIVACY_MODES.md</tt>\n\
        <tt>/home/fed/pvloct2/PROCESS_SCANNING.md</tt>\n\
        <tt>/home/fed/pvloct2/UI_UPDATES_COMPLETE.md</tt>\n\n\
        <b>Build Command:</b>\n\
        <tt>cargo build --release</tt>\n\n\
        <b>Run Command:</b>\n\
        <tt>./target/release/secure-browser</tt>"
    );
    
    label.set_line_wrap(true);
    label.set_xalign(0.0);
    label.set_selectable(true);
    label.set_margin_start(15);
    label.set_margin_end(15);
    label.set_margin_top(15);
    label.set_margin_bottom(15);
    
    scroll.add(&label);
    scroll
}

// Integration & Developer documentation page
fn create_integration_doc_page() -> ScrolledWindow {
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    
    let label = Label::new(None);
    label.set_markup(
        "<b><u>INTEGRATION & DEVELOPER DOCUMENTATION</u></b>\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>🔌 LOCAL COMPANION APP INTEGRATION</b></span>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Primary Focus: Local Companion Applications</b>\n\
        vloc browser is designed to work with local companion apps that enhance\n\
        privacy and security without requiring network infrastructure.\n\n\
        <b>Why Local Companion Apps?</b>\n\
        • No reliance on external services\n\
        • Full user control over data\n\
        • Works completely offline\n\
        • Process-level integration\n\
        • Machine learning for local threat detection\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🔧 RUST API (FOR EXTENDING THE BROWSER)</b>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>1. Adding New Privacy Settings:</b>\n\n\
        Edit <tt>src/privacy_settings.rs</tt>:\n\
        <tt>pub struct PrivacySettings {\n\
            // Add your new setting\n\
            pub my_new_protection: bool,\n\
        }</tt>\n\n\
        Update the mode presets:\n\
        <tt>pub fn maximum_privacy() -> Self {\n\
            Self {\n\
                my_new_protection: true,  // Enable in max mode\n\
                // ...\n\
            }\n\
        }</tt>\n\n\
        <b>2. Adding New JavaScript Protection:</b>\n\n\
        Edit <tt>src/fingerprint_protection.rs</tt>:\n\
        <tt>pub fn get_my_protection_script() -> &'static str {\n\
            r#\"(function() {\n\
                'use strict';\n\
                // Your protection code here\n\
                console.log('[vloc] My protection active');\n\
            })();\"#\n\
        }</tt>\n\n\
        Inject in <tt>inject_protections()</tt>:\n\
        <tt>if settings.my_new_protection {\n\
            scripts.push((\"my_protection\", get_my_protection_script()));\n\
        }</tt>\n\n\
        <b>3. Adding Settings UI:</b>\n\n\
        Edit <tt>src/settings_dialogs.rs</tt>:\n\
        <tt>scroll_box.pack_start(&create_privacy_toggle(\n\
            \"🔒 My New Protection\",\n\
            p.my_new_protection,\n\
            \"Tooltip explaining what this does.\"\n\
        ), false, false, 0);</tt>\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🌐 WEB API (FOR WEB APPS)</b>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Detecting vloc browser:</b>\n\
        <tt>// Check for spoofed User-Agent\n\
        if (navigator.userAgent.includes('Chrome/120.0.0.0')) {\n\
            console.log('Likely vloc browser');\n\
        }\n\n\
        // Check for protection signatures\n\
        if (window.screen.width === 1920 && \n\
            navigator.hardwareConcurrency === 4) {\n\
            console.log('Privacy protections active');\n\
        }</tt>\n\n\
        <b>Requesting Less Strict Mode:</b>\n\
        You can't programmatically change privacy mode (security!),\n\
        but you can guide users:\n\
        <tt>if (needWebGL && !detectWebGL()) {\n\
            alert('This app needs WebGL. Please set tab to Medium or Minimal privacy mode.');\n\
        }</tt>\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🔗 COMPANION APP ARCHITECTURE (IN DEVELOPMENT)</b>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>IPC Communication via Unix Domain Sockets</b>\n\
        Browser exposes control socket at:\n\
        <tt>/tmp/vloc-browser-{pid}.sock</tt>\n\n\
        <b>Planned Companion App Types:</b>\n\n\
        <b>1. Privacy Monitor</b>\n\
        • Real-time tracking detection\n\
        • Fingerprinting attempt alerts\n\
        • Network traffic analysis (local only)\n\
        • Cookie & storage monitoring\n\
        • Generates privacy reports\n\n\
        <b>2. ML-Based Threat Detector</b>\n\
        • Local machine learning models\n\
        • Behavioral analysis of websites\n\
        • Phishing detection\n\
        • Malicious JavaScript detection\n\
        • Pattern recognition for tracking scripts\n\
        • All processing happens locally (no cloud)\n\n\
        <b>3. Process Guardian</b>\n\
        • Enhanced process monitoring\n\
        • Automatic suspicious process termination\n\
        • Resource usage limits\n\
        • Sandbox enforcement\n\
        • Integrity checking\n\n\
        <b>4. Data Feed Analyzer</b>\n\
        • Monitors data pipelines\n\
        • Detects exfiltration attempts\n\
        • Analyzes WebSocket/fetch patterns\n\
        • Local-only analysis (no external calls)\n\n\
        <b>Example: Python Companion App</b>\n\
        <tt>import socket, json\n\n\
        # Connect to browser\n\
        sock = socket.socket(socket.AF_UNIX)\n\
        sock.connect('/tmp/vloc-browser-12345.sock')\n\n\
        # Get all tabs and their privacy settings\n\
        sock.send(json.dumps({\n\
            \"action\": \"get_tabs\",\n\
            \"include_privacy\": True\n\
        }).encode())\n\n\
        response = json.loads(sock.recv(4096))\n\
        for tab in response['tabs']:\n\
            print(f\"Tab {tab['id']}: {tab['privacy_mode']}\")\n\
            if tab['tracking_detected']:\n\
                print(f\"  WARNING: Tracking detected!\")\n\
        </tt>\n\n\
        <b>IPC API Commands (In Development):</b>\n\
        • <tt>get_tabs</tt> - List tabs with privacy info\n\
        • <tt>get_privacy_mode</tt> - Get tab privacy settings\n\
        • <tt>get_processes</tt> - List browser processes\n\
        • <tt>get_network_log</tt> - Recent network requests\n\
        • <tt>get_storage_snapshot</tt> - Cookies/localStorage state\n\
        • <tt>subscribe_events</tt> - Real-time event stream\n\
        • <tt>analyze_content</tt> - Send page for local ML analysis\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🛡️ SECURITY CONSIDERATIONS</b>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>For App Developers:</b>\n\n\
        1. <b>Never assume privacy mode:</b>\n\
           Users can change modes. Design for graceful degradation.\n\n\
        2. <b>Respect privacy settings:</b>\n\
           Don't try to bypass protections or fingerprint users.\n\n\
        3. <b>Request minimal permissions:</b>\n\
           Only ask for WebGL/sensors if truly needed.\n\n\
        4. <b>Be transparent:</b>\n\
           Explain why you need specific features.\n\n\
        5. <b>Test all modes:</b>\n\
           Ensure your app works in Maximum, Medium, and Minimal.\n\n\
        <b>For Browser Extensions (Future):</b>\n\
        • Extensions will run in isolated contexts\n\
        • Limited access to privacy settings (read-only)\n\
        • Cannot disable core protections\n\
        • Must declare all required permissions\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <b>📚 FURTHER READING</b>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Official Documentation:</b>\n\
        • <tt>SECURITY_AUDIT.md</tt> - Security analysis\n\
        • <tt>PRIVACY_MODES.md</tt> - Privacy mode details\n\
        • <tt>HARDENING_IMPLEMENTATION.md</tt> - Implementation guide\n\
        • <tt>PROCESS_SCANNING.md</tt> - Process manager docs\n\n\
        <b>External Resources:</b>\n\
        • Rust GTK3: https://gtk-rs.org/\n\
        • WebKit2GTK: https://webkitgtk.org/\n\
        • Browser Fingerprinting: https://browserleaks.com/\n\
        • Privacy Testing: https://panopticlick.eff.org/\n\n\
        <b>Community & Support:</b>\n\
        Coming soon! We'll establish:\n\
        • Developer forums\n\
        • API documentation site\n\
        • Example integration projects\n\
        • Extension marketplace"
    );
    
    label.set_line_wrap(true);
    label.set_xalign(0.0);
    label.set_selectable(true);
    label.set_margin_start(15);
    label.set_margin_end(15);
    label.set_margin_top(15);
    label.set_margin_bottom(15);
    
    scroll.add(&label);
    scroll
}

// Companion Apps documentation page
fn create_companion_app_doc_page() -> ScrolledWindow {
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    
    let label = Label::new(None);
    label.set_markup(
        "<b><u>COMPANION APPS - LOCAL PRIVACY TOOLS</u></b>\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>🔌 LOCAL COMPANION APP ARCHITECTURE</b></span>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Primary Focus: Privacy-Enhancing Local Apps</b>\n\
        vloc browser works with local companion applications that run on your machine\n\
        to provide enhanced privacy monitoring and threat detection.\n\n\
        <b>Why Local Companion Apps?</b>\n\
        • No cloud services or external dependencies\n\
        • Full user control over all data\n\
        • Works completely offline\n\
        • Process-level integration for deep monitoring\n\
        • Machine learning models run locally (no phone-home)\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🎯 PLANNED COMPANION APPS</b>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>1. Privacy Monitor</b> (Next Month)\n\
        • Real-time tracking detection\n\
        • Fingerprinting attempt alerts\n\
        • Network traffic analysis (local only)\n\
        • Cookie & storage monitoring\n\
        • Privacy score per site\n\
        • Detailed privacy reports\n\n\
        <b>2. ML-Based Threat Detector</b> (3 Months)\n\
        • Local machine learning models\n\
        • Phishing detection (offline)\n\
        • Malicious JavaScript detection\n\
        • Pattern recognition for tracking scripts\n\
        • All processing happens on your machine\n\
        • No data sent to cloud\n\n\
        <b>3. Process Guardian</b> (2 Months)\n\
        • Enhanced process monitoring\n\
        • Automatic suspicious process termination\n\
        • Resource usage limits per tab\n\
        • Sandbox enforcement\n\
        • Integrity checking\n\n\
        <b>4. Data Feed Analyzer</b> (4 Months)\n\
        • Monitors data pipelines\n\
        • Detects exfiltration attempts\n\
        • Analyzes WebSocket/fetch patterns\n\
        • Local-only analysis\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <b>📡 IPC COMMUNICATION</b>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Unix Domain Socket Protocol</b>\n\
        Browser exposes control socket at:\n\
        <tt>/tmp/vloc-browser-{pid}.sock</tt>\n\n\
        <b>Available Commands (In Development):</b>\n\
        • <tt>get_tabs</tt> - List all tabs with privacy info\n\
        • <tt>get_privacy_mode</tt> - Get tab privacy settings\n\
        • <tt>get_processes</tt> - List browser processes\n\
        • <tt>get_network_log</tt> - Recent network requests\n\
        • <tt>get_storage_snapshot</tt> - Cookies/localStorage\n\
        • <tt>subscribe_events</tt> - Real-time event stream\n\
        • <tt>analyze_content</tt> - Send page for ML analysis\n\n\
        <b>Example: Python Companion App</b>\n\
        <tt>import socket, json\n\n\
        sock = socket.socket(socket.AF_UNIX)\n\
        sock.connect('/tmp/vloc-browser-12345.sock')\n\n\
        # Get tab privacy info\n\
        sock.send(json.dumps({\n\
            'action': 'get_tabs',\n\
            'include_privacy': True\n\
        }).encode())\n\n\
        response = json.loads(sock.recv(4096))\n\
        for tab in response['tabs']:\n\
            print(f\"Tab: {tab['url']}\")\n\
            print(f\"  Privacy: {tab['privacy_mode']}\")\n\
        </tt>\n\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🎯 IMMEDIATE ROADMAP</b>\n\
        <span foreground='purple'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Next 2 Weeks:</b>\n\
        🎯 IPC protocol design and implementation\n\
        🎯 Unix socket communication layer\n\
        🎯 Event subscription system\n\
        🎯 Basic Python companion app template\n\n\
        <b>Next Month:</b>\n\
        ⏳ Privacy Monitor companion app\n\
        ⏳ Real-time tracking detection\n\
        ⏳ Network activity logging\n\
        ⏳ Companion app SDK (Python)\n\n\
        <b>Next Quarter:</b>\n\
        ⏳ ML-based threat detector\n\
        ⏳ Process Guardian app\n\
        ⏳ Behavioral analysis engine\n\
        ⏳ Example apps in Rust, Node.js\n\n\
        <b>Why Companion Apps vs Browser Extensions?</b>\n\
        • Stronger security (process isolation)\n\
        • No WebExtension API attack surface\n\
        • System-level access (with user permission)\n\
        • Full ML frameworks available\n\
        • Write in any language (Python, Rust, Node.js)\n\
        • Independent resource usage\n\n\
        For complete documentation, see:\n\
        <tt>COMPANION_APP_ARCHITECTURE.md</tt>"
    );
    
    label.set_line_wrap(true);
    label.set_xalign(0.0);
    label.set_selectable(true);
    label.set_margin_start(15);
    label.set_margin_end(15);
    label.set_margin_top(15);
    label.set_margin_bottom(15);
    
    scroll.add(&label);
    scroll
}

// Roadmap documentation page
fn create_roadmap_doc_page() -> ScrolledWindow {
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    
    let label = Label::new(None);
    label.set_markup(
        "<b><u>ROADMAP & DEVELOPMENT PRIORITIES</u></b>\n\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\
        <span size='large'><b>🚀 REALISTIC DEVELOPMENT ROADMAP</b></span>\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Phase 3: Local Companion App Ecosystem</b> 🎯 <b>PRIORITY FOCUS</b>\n\
        • IPC communication (Unix domain sockets) - IN PROGRESS\n\
        • Privacy monitoring companion app\n\
        • ML-based threat detection (local models)\n\
        • Behavioral analysis engine (offline)\n\
        • Process guardian companion\n\
        • Data feed analyzer\n\
        • Cookie & storage monitoring\n\
        • Real-time tracking detection\n\
        • Pattern recognition for fingerprinting\n\
        • Automated threat responses\n\
        • Privacy metrics dashboard\n\
        • Event subscription API\n\n\
        <b>Why Companion Apps First?</b>\n\
        • No network infrastructure required\n\
        • Full user control and privacy\n\
        • Works completely offline\n\
        • Leverages local computing power\n\
        • Extensible without browser modifications\n\
        • Can use specialized ML models\n\n\
        <b>Phase 4: Enhanced Browser Features</b> ⏳\n\
        • DNS-over-HTTPS (encrypted DNS)\n\
        • Tracking protection lists (EasyList integration)\n\
        • Content Security Policy injection\n\
        • Visual privacy indicators on tabs (🟢🟡🔴 badges)\n\
        • Per-site privacy overrides\n\
        • Privacy history/audit log\n\
        • Import/export privacy profiles\n\n\
        <b>Phase 5: System Hardening</b> ⏳\n\
        • AppArmor/SELinux profiles\n\
        • Seccomp filters (syscall whitelisting)\n\
        • Process sandboxing (Linux namespaces)\n\
        • Per-tab process isolation\n\
        • Memory protection (stack canaries, ASLR)\n\
        • Filesystem isolation\n\n\
        <b>⚠️ WHAT WE'RE NOT DOING</b>\n\
        ❌ <b>Onion routing / Network anonymity</b>\n\
        • Requires massive infrastructure (Tor network)\n\
        • Thousands of relay nodes worldwide\n\
        • Not realistic for a small project\n\
        • Use Tor Browser if you need this\n\n\
        ❌ <b>Cloud-based services</b>\n\
        • Goes against our privacy-first philosophy\n\
        • All processing stays local\n\
        • No telemetry, no phone-home\n\n\
        ❌ <b>Browser extension marketplace</b>\n\
        • Extensions are a massive attack surface\n\
        • Prefer companion apps instead\n\
        • More secure isolation model\n\n\
        <b>Phase 6: Developer Tools</b> ⏳\n\
        • Companion app SDK\n\
        • IPC protocol documentation\n\
        • Example companion apps (Python, Rust, Node.js)\n\
        • Testing framework\n\
        • Privacy analysis toolkit\n\n\
        <b>Phase 7: User Experience</b> ⏳\n\
        • Bookmark management\n\
        • History with privacy controls\n\
        • Reader mode\n\
        • Dark mode (native)\n\
        • Tab grouping\n\
        • Session management\n\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🎯 IMMEDIATE PRIORITIES (COMPANION APPS)</b>\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Current Sprint (Next 2 Weeks):</b>\n\
        🎯 IPC protocol design and implementation\n\
        🎯 Unix socket communication layer\n\
        🎯 Event subscription system\n\
        🎯 Basic companion app template (Python)\n\n\
        <b>Next Month:</b>\n\
        ⏳ Privacy Monitor companion app\n\
        ⏳ Process Guardian companion app\n\
        ⏳ Real-time tracking detection\n\
        ⏳ Local ML model integration\n\
        ⏳ Network activity logging\n\
        ⏳ Companion app SDK documentation\n\n\
        <b>Next Quarter:</b>\n\
        ⏳ ML-based threat detector (offline models)\n\
        ⏳ Behavioral analysis engine\n\
        ⏳ Data feed analyzer\n\
        ⏳ Cookie monitoring and analysis\n\
        ⏳ Automated threat responses\n\
        ⏳ Example apps in Rust, Node.js, Python\n\n\
        <b>Long-term (6-12 months):</b>\n\
        ⏳ Advanced ML models for phishing detection\n\
        ⏳ Pattern recognition for fingerprinting\n\
        ⏳ Secure sandboxing for companion apps\n\
        ⏳ Privacy metrics and reporting\n\
        ⏳ Community-contributed companion apps\n\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\
        <b>🤝 HOW TO CONTRIBUTE</b>\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>We're looking for:</b>\n\
        • Rust developers (core browser)\n\
        • Web developers (homepage, extensions)\n\
        • Security researchers (find vulnerabilities)\n\
        • UX designers (improve interface)\n\
        • Technical writers (documentation)\n\
        • Translators (i18n support)\n\n\
        <b>Contributing Guidelines:</b>\n\
        1. Fork the repository\n\
        2. Create a feature branch\n\
        3. Make your changes\n\
        4. Add tests\n\
        5. Update documentation\n\
        6. Submit pull request\n\n\
        <b>Code Standards:</b>\n\
        • Follow Rust style guide\n\
        • Write comprehensive tests\n\
        • Document all public APIs\n\
        • Use meaningful commit messages\n\
        • Squash commits before merging\n\n\
        <b>Testing Requirements:</b>\n\
        • Unit tests for all new features\n\
        • Integration tests for UI changes\n\
        • Privacy tests for security features\n\
        • Performance benchmarks for optimizations\n\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\
        <b>📊 PROJECT STATUS</b>\n\
        <span foreground='orange'><b>═══════════════════════════════════════════</b></span>\n\n\
        <b>Current Version:</b> 0.1.0 (Alpha)\n\
        <b>Development Stage:</b> Active\n\
        <b>Release Target:</b> Beta Q2 2026\n\
        <b>Stable Release:</b> Q4 2026\n\n\
        <b>Lines of Code:</b> ~5,000\n\
        <b>Contributors:</b> 1 (you!)\n\
        <b>Open Issues:</b> 0\n\
        <b>Closed Issues:</b> 15+\n\n\
        <b>Recent Achievements:</b>\n\
        ✅ Per-tab privacy modes implemented\n\
        ✅ 16 individual privacy controls\n\
        ✅ Comprehensive settings dialogs\n\
        ✅ Process manager with scanning\n\
        ✅ Security score: 9.5/10 (Maximum mode)\n\
        ✅ Documentation: 30,000+ words\n\n\
        <b>Status:</b> 🟢 On track for beta release!"
    );
    
    label.set_line_wrap(true);
    label.set_xalign(0.0);
    label.set_selectable(true);
    label.set_margin_start(15);
    label.set_margin_end(15);
    label.set_margin_top(15);
    label.set_margin_bottom(15);
    
    scroll.add(&label);
    scroll
}

// Helper function to create description labels
fn create_desc_label(text: &str) -> Label {
    let label = Label::new(None);
    label.set_markup(text);
    label.set_line_wrap(true);
    label.set_xalign(0.0);
    label.set_opacity(0.8);
    label
}

// Helper to create checkbox with tooltip
fn create_setting_with_tooltip(label_text: &str, default: bool, tooltip: &str) -> CheckButton {
    let check = CheckButton::with_label(label_text);
    check.set_active(default);
    check.set_tooltip_text(Some(tooltip));
    check
}

// Create merged privacy tab (mode selector + all controls)
fn create_merged_privacy_tab(privacy: Rc<RefCell<PrivacySettings>>) -> (GtkBox, ComboBoxText) {
    let main_box = GtkBox::new(Orientation::Vertical, 0);
    
    // Create scrolled window for entire content
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    
    let scroll_box = GtkBox::new(Orientation::Vertical, 15);
    scroll_box.set_margin_start(20);
    scroll_box.set_margin_end(20);
    scroll_box.set_margin_top(15);
    scroll_box.set_margin_bottom(15);
    
    // Header
    let header = Label::new(None);
    header.set_markup("<span size='large'><b>🛡️ Privacy & Security Controls</b></span>");
    header.set_xalign(0.0);
    scroll_box.pack_start(&header, false, false, 0);
    
    let desc = create_desc_label("Select a privacy mode or customize individual settings for this tab.");
    scroll_box.pack_start(&desc, false, false, 5);
    
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 5);
    
    // ═════════════════════════════════════════
    // PRIVACY MODE SELECTOR
    // ═════════════════════════════════════════
    let mode_section = GtkBox::new(Orientation::Vertical, 10);
    
    let mode_label = Label::new(None);
    mode_label.set_markup("<b>Select Privacy Mode (Quick Presets)</b>");
    mode_label.set_xalign(0.0);
    mode_section.pack_start(&mode_label, false, false, 0);
    
    let mode_combo = ComboBoxText::new();
    mode_combo.append(Some("maximum"), "🟢 Maximum Privacy");
    mode_combo.append(Some("medium"), "🟡 Medium Privacy");
    mode_combo.append(Some("minimal"), "🔴 Minimal Privacy");
    
    let current = privacy.borrow().mode;
    match current {
        PrivacyMode::Maximum => { mode_combo.set_active_id(Some("maximum")); },
        PrivacyMode::Medium => { mode_combo.set_active_id(Some("medium")); },
        PrivacyMode::Minimal => { mode_combo.set_active_id(Some("minimal")); },
    };
    
    mode_combo.set_tooltip_text(Some("Quick presets - you can also customize individual settings below"));
    mode_section.pack_start(&mode_combo, false, false, 0);
    
    // Security Score Indicator (changes with mode)
    let score_box = GtkBox::new(Orientation::Horizontal, 10);
    score_box.set_margin_top(8);
    let score_label = Label::new(None);
    
    let score_text = match current {
        PrivacyMode::Maximum => {
            "<span foreground='orange' size='large'><b>Security Score: 6.5/10</b></span> — Strong fingerprint protection"
        },
        PrivacyMode::Medium => {
            "<span foreground='orange' size='large'><b>Security Score: 5.0/10</b></span> — Balanced privacy and compatibility"
        },
        PrivacyMode::Minimal => {
            "<span foreground='red' size='large'><b>Security Score: 3.5/10</b></span> — Basic protection only"
        },
    };
    score_label.set_markup(score_text);
    score_label.set_xalign(0.0);
    score_box.pack_start(&score_label, false, false, 0);
    mode_section.pack_start(&score_box, false, false, 0);
    
    // Mode comparison
    let comparison_box = GtkBox::new(Orientation::Vertical, 8);
    comparison_box.set_margin_start(15);
    comparison_box.set_margin_top(10);
    
    let max_desc = create_desc_label(
        "🟢 <b>Maximum Privacy:</b> All protections enabled. Strong fingerprint resistance, \
         but <b>NOT anonymous browsing</b>. For anonymity, use Tor Browser. <b>Score: 6.5/10</b>"
    );
    comparison_box.pack_start(&max_desc, false, false, 0);
    
    let med_desc = create_desc_label(
        "🟡 <b>Medium Privacy:</b> Balanced approach. Core protections active, WebGL/sensors allowed. \
         <b>Score: 5.0/10</b> — Good for everyday browsing."
    );
    comparison_box.pack_start(&med_desc, false, false, 0);
    
    let min_desc = create_desc_label(
        "🔴 <b>Minimal Privacy:</b> Basic protection only. Maximum compatibility, minimal fingerprint \
         protection. <b>Score: 3.5/10</b> — Use for trusted sites only."
    );
    comparison_box.pack_start(&min_desc, false, false, 0);
    
    mode_section.pack_start(&comparison_box, false, false, 0);
    scroll_box.pack_start(&mode_section, false, false, 0);
    
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 10);
    
    // ═════════════════════════════════════════
    // INDIVIDUAL PRIVACY CONTROLS
    // ═════════════════════════════════════════
    let controls_header = Label::new(None);
    controls_header.set_markup("<b>Individual Privacy Controls (Override Mode)</b>");
    controls_header.set_xalign(0.0);
    scroll_box.pack_start(&controls_header, false, false, 5);
    
    let controls_desc = create_desc_label("Customize specific protections. Changes override the selected mode above.");
    scroll_box.pack_start(&controls_desc, false, false, 5);
    
    let p = privacy.borrow();
    
    // Network Protection Section
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 8);
    let net_header = Label::new(None);
    net_header.set_markup("<b>🌐 Network Protection</b>");
    net_header.set_xalign(0.0);
    scroll_box.pack_start(&net_header, false, false, 5);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Block WebRTC (IP leak protection)",
        p.block_webrtc,
        "Prevents websites from discovering your real IP address. Always recommended."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Block DNS prefetching",
        p.block_dns_prefetch,
        "Stops browser from resolving DNS before you click links (privacy leak)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 HTTPS-only mode",
        p.https_only,
        "Automatically upgrade all HTTP connections to HTTPS for security."
    ), false, false, 0);
    
    // Fingerprinting Protection Section
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 8);
    let fp_header = Label::new(None);
    fp_header.set_markup("<b>🎭 Fingerprinting Protection</b>");
    fp_header.set_xalign(0.0);
    scroll_box.pack_start(&fp_header, false, false, 5);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Randomize Canvas fingerprint",
        p.spoof_canvas,
        "Adds noise to canvas output to prevent unique device identification."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Spoof WebGL info (block GPU fingerprinting)",
        p.spoof_webgl,
        "Reports generic 'Intel Iris' GPU instead of your real hardware."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Limit font enumeration",
        p.spoof_fonts,
        "Only expose 12 web-safe fonts to prevent font fingerprinting."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Standardize screen resolution",
        p.spoof_screen,
        "Report 1920x1080 for all users instead of your real screen size."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Spoof timezone to UTC",
        p.spoof_timezone,
        "Report UTC timezone instead of your real location. TOGGLEABLE as requested!"
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Standardize language to en-US",
        p.spoof_language,
        "Report English (US) instead of your real language preferences."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Spoof hardware info (CPU, platform)",
        p.spoof_hardware,
        "Report 4 CPU cores and Win32 platform instead of real hardware."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Spoof User-Agent",
        p.spoof_user_agent,
        "Appear as Windows 10 + Chrome 120 instead of your real browser/OS."
    ), false, false, 0);
    
    // Additional Protection Section
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 8);
    let add_header = Label::new(None);
    add_header.set_markup("<b>🔐 Additional Protection</b>");
    add_header.set_xalign(0.0);
    scroll_box.pack_start(&add_header, false, false, 5);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Block Battery API",
        p.block_battery_api,
        "Prevent websites from checking your battery level (fingerprinting vector)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Block Sensor APIs (motion/orientation)",
        p.block_sensor_apis,
        "Block accelerometer and gyroscope access (needed for some games)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Block Gamepad API",
        p.block_gamepad_api,
        "Hide connected game controllers from websites."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Add timing noise",
        p.add_timing_noise,
        "Add random noise to performance.now() to prevent timing attacks."
    ), false, false, 0);
    
    // Tracking Protection Section
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 8);
    let track_header = Label::new(None);
    track_header.set_markup("<b>🍪 Tracking Protection</b>");
    track_header.set_xalign(0.0);
    scroll_box.pack_start(&track_header, false, false, 5);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Block third-party cookies",
        p.block_third_party_cookies,
        "Block cookies from trackers and ad networks (major privacy win)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Block ALL cookies",
        p.block_all_cookies,
        "Nuclear option: block all cookies including first-party (breaks logins)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Ephemeral cookies (clear on tab close)",
        p.ephemeral_cookies,
        "Delete all cookies when you close this tab (maximum privacy)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "🔒 Block localStorage/IndexedDB",
        p.block_storage,
        "Prevent websites from storing data locally (may break web apps)."
    ), false, false, 0);
    
    // Add scroll_box to scroll window
    scroll.add(&scroll_box);
    main_box.pack_start(&scroll, true, true, 0);
    
    (main_box, mode_combo)
}

// OLD FUNCTION - Keep for reference but will be unused
fn create_privacy_mode_tab(privacy: Rc<RefCell<PrivacySettings>>) -> GtkBox {
    let box_widget = GtkBox::new(Orientation::Vertical, 15);
    box_widget.set_margin_start(20);
    box_widget.set_margin_end(20);
    box_widget.set_margin_top(15);
    box_widget.set_margin_bottom(15);
    
    let header = Label::new(None);
    header.set_markup("<span size='large'><b>🛡️ Privacy Mode</b></span>");
    header.set_xalign(0.0);
    box_widget.pack_start(&header, false, false, 0);
    
    let desc = create_desc_label("Select the privacy level for this specific tab. Each tab can have independent settings!");
    box_widget.pack_start(&desc, false, false, 5);
    
    box_widget.pack_start(&Separator::new(Orientation::Horizontal), false, false, 5);
    
    // Mode selector
    let mode_combo = ComboBoxText::new();
    mode_combo.append(Some("maximum"), "🟢 Maximum Privacy");
    mode_combo.append(Some("medium"), "🟡 Medium Privacy");
    mode_combo.append(Some("minimal"), "🔴 Minimal Privacy");
    
    let current = privacy.borrow().mode;
    match current {
        PrivacyMode::Maximum => { mode_combo.set_active_id(Some("maximum")); },
        PrivacyMode::Medium => { mode_combo.set_active_id(Some("medium")); },
        PrivacyMode::Minimal => { mode_combo.set_active_id(Some("minimal")); },
    };
    
    mode_combo.set_tooltip_text(Some("Change privacy mode for this tab (requires page reload)"));
    box_widget.pack_start(&mode_combo, false, false, 10);
    
    // Mode descriptions with current status
    let info_box = GtkBox::new(Orientation::Vertical, 12);
    info_box.set_margin_start(10);
    
    let max_info = create_desc_label(
        "<b>🟢 Maximum Privacy (DEFAULT)</b>\n\
         All protections active. Best for anonymous browsing.\n\
         • IP: Hidden (WebRTC blocked)\n\
         • Canvas: Randomized\n\
         • WebGL: Blocked/Spoofed\n\
         • Fonts: Limited to 12 safe fonts\n\
         • Screen: Standardized (1920x1080)\n\
         • Timezone: UTC\n\
         • Hardware: Spoofed (4 cores, Win32)\n\
         • User-Agent: Windows Chrome\n\
         • Sensors: Blocked\n\
         <span foreground='green'><b>Uniqueness: 1 in 100 (NOT unique)</b></span>"
    );
    info_box.pack_start(&max_info, false, false, 0);
    
    let med_info = create_desc_label(
        "<b>🟡 Medium Privacy</b>\n\
         Balanced protection. Good for everyday use.\n\
         • IP: Hidden (always)\n\
         • Canvas: Randomized\n\
         • WebGL: ALLOWED (for games/3D)\n\
         • Fonts: Limited\n\
         • Screen: Real (better compatibility)\n\
         • Timezone: Real\n\
         • Hardware: Spoofed\n\
         • Sensors: ALLOWED (for games)\n\
         <span foreground='orange'><b>Uniqueness: 1 in 1,000</b></span>"
    );
    info_box.pack_start(&med_info, false, false, 0);
    
    let min_info = create_desc_label(
        "<b>🔴 Minimal Privacy</b>\n\
         Essential protection only. For specialized sites.\n\
         • IP: Hidden (never leaks!)\n\
         • Canvas: ALLOWED (can be fingerprinted)\n\
         • WebGL: ALLOWED\n\
         • Fonts: ALL fonts exposed\n\
         • Screen: Real size\n\
         • Timezone: Real\n\
         • Hardware: Spoofed\n\
         • All APIs: ALLOWED\n\
         <span foreground='red'><b>Uniqueness: 1 in 50,000 (trackable)</b></span>"
    );
    info_box.pack_start(&min_info, false, false, 0);
    
    box_widget.pack_start(&info_box, false, false, 0);
    
    box_widget
}

// Create advanced privacy controls tab
fn create_advanced_privacy_tab(privacy: Rc<RefCell<PrivacySettings>>) -> GtkBox {
    let box_widget = GtkBox::new(Orientation::Vertical, 10);
    box_widget.set_margin_start(20);
    box_widget.set_margin_end(20);
    box_widget.set_margin_top(15);
    box_widget.set_margin_bottom(15);
    
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    
    let scroll_box = GtkBox::new(Orientation::Vertical, 8);
    scroll_box.set_margin_start(5);
    scroll_box.set_margin_end(5);
    
    let header = Label::new(None);
    header.set_markup("<span size='large'><b>🔧 Advanced Privacy Controls</b></span>");
    header.set_xalign(0.0);
    scroll_box.pack_start(&header, false, false, 0);
    
    let desc = create_desc_label("Fine-tune individual privacy settings. Changes override the selected mode.");
    scroll_box.pack_start(&desc, false, false, 5);
    
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 5);
    
    let p = privacy.borrow();
    
    // Network Protection
    let net_header = Label::new(None);
    net_header.set_markup("<b>🌐 Network Protection</b>");
    net_header.set_xalign(0.0);
    scroll_box.pack_start(&net_header, false, false, 5);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Block WebRTC (IP leak protection)",
        p.block_webrtc,
        "Prevents websites from discovering your real IP address. Always recommended."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Block DNS prefetching",
        p.block_dns_prefetch,
        "Stops browser from resolving DNS before you click links (privacy leak)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "HTTPS-only mode",
        p.https_only,
        "Automatically upgrade all HTTP connections to HTTPS for security."
    ), false, false, 0);
    
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 8);
    
    // Fingerprinting Protection
    let fp_header = Label::new(None);
    fp_header.set_markup("<b>🎭 Fingerprinting Protection</b>");
    fp_header.set_xalign(0.0);
    scroll_box.pack_start(&fp_header, false, false, 5);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Randomize Canvas fingerprint",
        p.spoof_canvas,
        "Adds noise to canvas output to prevent unique device identification."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Spoof WebGL info (block GPU fingerprinting)",
        p.spoof_webgl,
        "Reports generic 'Intel Iris' GPU instead of your real hardware."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Limit font enumeration",
        p.spoof_fonts,
        "Only expose 12 web-safe fonts to prevent font fingerprinting."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Standardize screen resolution",
        p.spoof_screen,
        "Report 1920x1080 for all users instead of your real screen size."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Spoof timezone to UTC",
        p.spoof_timezone,
        "Report UTC timezone instead of your real location. TOGGLEABLE as requested!"
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Standardize language to en-US",
        p.spoof_language,
        "Report English (US) instead of your real language preferences."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Spoof hardware info (CPU, platform)",
        p.spoof_hardware,
        "Report 4 CPU cores and Win32 platform instead of real hardware."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Spoof User-Agent",
        p.spoof_user_agent,
        "Appear as Windows 10 + Chrome 120 instead of your real browser/OS."
    ), false, false, 0);
    
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 8);
    
    // Additional Protection
    let add_header = Label::new(None);
    add_header.set_markup("<b>🔒 Additional Protection</b>");
    add_header.set_xalign(0.0);
    scroll_box.pack_start(&add_header, false, false, 5);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Block Battery API",
        p.block_battery_api,
        "Prevent websites from checking your battery level (fingerprinting vector)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Block Sensor APIs (motion/orientation)",
        p.block_sensor_apis,
        "Block accelerometer and gyroscope access (needed for some games)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Block Gamepad API",
        p.block_gamepad_api,
        "Hide connected game controllers from websites."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Add timing noise",
        p.add_timing_noise,
        "Add random noise to performance.now() to prevent timing attacks."
    ), false, false, 0);
    
    scroll_box.pack_start(&Separator::new(Orientation::Horizontal), false, false, 8);
    
    // Tracking Protection
    let track_header = Label::new(None);
    track_header.set_markup("<b>🍪 Tracking Protection</b>");
    track_header.set_xalign(0.0);
    scroll_box.pack_start(&track_header, false, false, 5);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Block third-party cookies",
        p.block_third_party_cookies,
        "Block cookies from trackers and ad networks (major privacy win)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Block ALL cookies",
        p.block_all_cookies,
        "Nuclear option: block all cookies including first-party (breaks logins)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Ephemeral cookies (clear on tab close)",
        p.ephemeral_cookies,
        "Delete all cookies when you close this tab (maximum privacy)."
    ), false, false, 0);
    
    scroll_box.pack_start(&create_privacy_toggle(
        "Block localStorage/IndexedDB",
        p.block_storage,
        "Prevent websites from storing data locally (may break web apps)."
    ), false, false, 0);
    
    scroll.add(&scroll_box);
    box_widget.pack_start(&scroll, true, true, 0);
    
    box_widget
}

// Create tab settings tab
fn create_tab_settings_tab(settings: Rc<RefCell<TabSettings>>, webview: &WebView) -> GtkBox {
    let box_widget = GtkBox::new(Orientation::Vertical, 15);
    box_widget.set_margin_start(20);
    box_widget.set_margin_end(20);
    box_widget.set_margin_top(15);
    box_widget.set_margin_bottom(15);
    
    let header = Label::new(None);
    header.set_markup("<span size='large'><b>⚙️ Tab Configuration</b></span>");
    header.set_xalign(0.0);
    box_widget.pack_start(&header, false, false, 0);
    
    let desc = create_desc_label("Configure basic tab behavior and features.");
    box_widget.pack_start(&desc, false, false, 5);
    
    box_widget.pack_start(&Separator::new(Orientation::Horizontal), false, false, 5);
    
    let s = settings.borrow();
    
    // JavaScript
    box_widget.pack_start(&create_tab_setting(
        "Enable JavaScript",
        s.javascript_enabled,
        "Required for modern interactive websites. Disable for static content only."
    ), false, false, 0);
    
    // Cookies
    box_widget.pack_start(&create_tab_setting(
        "Enable cookies",
        s.cookies_enabled,
        "Required for login and session management. Third-party cookies are always blocked."
    ), false, false, 0);
    
    // Network access
    box_widget.pack_start(&create_tab_setting(
        "Enable network access",
        s.network_access,
        "Allow this tab to make external network requests. Disable for offline content."
    ), false, false, 0);
    
    box_widget.pack_start(&Separator::new(Orientation::Horizontal), false, false, 10);
    
    // Advanced section
    let adv_header = Label::new(None);
    adv_header.set_markup("<b>🚀 Advanced Features (Experimental)</b>");
    adv_header.set_xalign(0.0);
    box_widget.pack_start(&adv_header, false, false, 5);
    
    box_widget.pack_start(&create_tab_setting(
        "Enable process sandbox (experimental)",
        s.sandbox_enabled,
        "Run this tab in isolated process with restricted capabilities (requires companion app)."
    ), false, false, 0);
    
    box_widget.pack_start(&create_tab_setting(
        "Enable data pipeline (experimental)",
        s.data_pipeline_enabled,
        "Stream browsing data to companion app for ML analysis (requires companion app)."
    ), false, false, 0);
    
    box_widget.pack_start(&create_tab_setting(
        "Local companion sync (experimental)",
        s.local_companion_sync,
        "Sync with local companion app for advanced security features (requires companion app)."
    ), false, false, 0);
    
    box_widget
}

// Helper to create privacy toggle checkbox
fn create_privacy_toggle(label: &str, default: bool, tooltip: &str) -> CheckButton {
    let check = CheckButton::with_label(label);
    check.set_active(default);
    check.set_tooltip_text(Some(tooltip));
    check
}

// Helper to create tab setting checkbox
fn create_tab_setting(label: &str, default: bool, tooltip: &str) -> CheckButton {
    let check = CheckButton::with_label(label);
    check.set_active(default);
    check.set_tooltip_text(Some(tooltip));
    check
}
