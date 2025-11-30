// Privacy Settings Module
// Per-tab privacy configuration with 3 privacy modes

use serde::{Deserialize, Serialize};

/// Privacy mode for a tab
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PrivacyMode {
    /// GREEN: Maximum privacy - all anti-tracking features enabled
    Maximum,
    
    /// YELLOW: Medium privacy - balanced protection
    Medium,
    
    /// RED: Minimal privacy - IP protection, no cookies, hardware spoofing only
    Minimal,
}

impl PrivacyMode {
    pub fn color(&self) -> &'static str {
        match self {
            PrivacyMode::Maximum => "🟢",
            PrivacyMode::Medium => "🟡",
            PrivacyMode::Minimal => "🔴",
        }
    }
    
    pub fn name(&self) -> &'static str {
        match self {
            PrivacyMode::Maximum => "Maximum Privacy",
            PrivacyMode::Medium => "Medium Privacy",
            PrivacyMode::Minimal => "Minimal Privacy",
        }
    }
    
    pub fn description(&self) -> &'static str {
        match self {
            PrivacyMode::Maximum => "All privacy & anti-tracking features enabled",
            PrivacyMode::Medium => "Balanced protection with better compatibility",
            PrivacyMode::Minimal => "IP protection, no cookies, hardware spoofing only",
        }
    }
}

/// Per-tab privacy settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySettings {
    /// Current privacy mode
    pub mode: PrivacyMode,
    
    // Network Protection
    pub block_webrtc: bool,          // IP leak protection
    pub block_dns_prefetch: bool,    // DNS leak protection
    pub https_only: bool,            // Force HTTPS
    
    // Fingerprinting Protection
    pub spoof_canvas: bool,          // Canvas randomization
    pub spoof_webgl: bool,           // WebGL spoofing
    pub spoof_fonts: bool,           // Font enumeration blocking
    pub spoof_screen: bool,          // Screen resolution standardization
    pub spoof_timezone: bool,        // Timezone spoofing to UTC
    pub spoof_language: bool,        // Language standardization
    pub spoof_hardware: bool,        // CPU cores, platform, etc.
    pub spoof_user_agent: bool,      // User-Agent spoofing
    
    // Additional Protection
    pub block_battery_api: bool,     // Battery status API
    pub block_sensor_apis: bool,     // Motion/orientation sensors
    pub block_gamepad_api: bool,     // Gamepad enumeration
    pub add_timing_noise: bool,      // Timing attack mitigation
    
    // Tracking Protection
    pub block_third_party_cookies: bool,
    pub block_all_cookies: bool,
    pub ephemeral_cookies: bool,     // Clear on tab close
    pub block_storage: bool,         // localStorage/IndexedDB
}

impl PrivacySettings {
    /// Default settings (Maximum privacy)
    pub fn new() -> Self {
        Self::maximum_privacy()
    }
    
    /// GREEN mode: Maximum privacy
    pub fn maximum_privacy() -> Self {
        Self {
            mode: PrivacyMode::Maximum,
            
            // Network Protection (ALL ON)
            block_webrtc: true,
            block_dns_prefetch: true,
            https_only: true,
            
            // Fingerprinting Protection (ALL ON)
            spoof_canvas: true,
            spoof_webgl: true,
            spoof_fonts: true,
            spoof_screen: true,
            spoof_timezone: true,
            spoof_language: true,
            spoof_hardware: true,
            spoof_user_agent: true,
            
            // Additional Protection (ALL ON)
            block_battery_api: true,
            block_sensor_apis: true,
            block_gamepad_api: true,
            add_timing_noise: true,
            
            // Tracking Protection (ALL ON)
            block_third_party_cookies: true,
            block_all_cookies: false,  // Allow first-party
            ephemeral_cookies: true,
            block_storage: false,      // Allow storage for functionality
        }
    }
    
    /// YELLOW mode: Medium privacy (balanced)
    pub fn medium_privacy() -> Self {
        Self {
            mode: PrivacyMode::Medium,
            
            // Network Protection (CORE ONLY)
            block_webrtc: true,        // Always block IP leaks
            block_dns_prefetch: false,
            https_only: true,
            
            // Fingerprinting Protection (SELECTIVE)
            spoof_canvas: true,        // Keep canvas protection
            spoof_webgl: false,        // Allow WebGL (games, 3D)
            spoof_fonts: true,         // Keep font protection
            spoof_screen: false,       // Allow real screen size
            spoof_timezone: false,     // Allow real timezone
            spoof_language: false,     // Allow real language
            spoof_hardware: true,      // Keep hardware spoofing
            spoof_user_agent: true,    // Keep UA spoofing
            
            // Additional Protection (SELECTIVE)
            block_battery_api: true,
            block_sensor_apis: false,  // Allow sensors (games)
            block_gamepad_api: false,  // Allow gamepad
            add_timing_noise: true,
            
            // Tracking Protection (MODERATE)
            block_third_party_cookies: true,
            block_all_cookies: false,
            ephemeral_cookies: false,  // Persistent cookies allowed
            block_storage: false,
        }
    }
    
    /// RED mode: Minimal privacy (IP + cookies + hardware only)
    pub fn minimal_privacy() -> Self {
        Self {
            mode: PrivacyMode::Minimal,
            
            // Network Protection (IP ONLY)
            block_webrtc: true,        // Always block IP leaks
            block_dns_prefetch: false,
            https_only: false,
            
            // Fingerprinting Protection (HARDWARE ONLY)
            spoof_canvas: false,
            spoof_webgl: false,
            spoof_fonts: false,
            spoof_screen: false,
            spoof_timezone: false,
            spoof_language: false,
            spoof_hardware: true,      // Keep hardware spoofing
            spoof_user_agent: false,
            
            // Additional Protection (OFF)
            block_battery_api: false,
            block_sensor_apis: false,
            block_gamepad_api: false,
            add_timing_noise: false,
            
            // Tracking Protection (COOKIES ONLY)
            block_third_party_cookies: true,  // Block 3rd party
            block_all_cookies: false,
            ephemeral_cookies: false,
            block_storage: false,
        }
    }
    
    /// Set privacy mode and update all settings accordingly
    pub fn set_mode(&mut self, mode: PrivacyMode) {
        *self = match mode {
            PrivacyMode::Maximum => Self::maximum_privacy(),
            PrivacyMode::Medium => Self::medium_privacy(),
            PrivacyMode::Minimal => Self::minimal_privacy(),
        };
    }
    
    /// Check if canvas protection is enabled
    pub fn is_canvas_enabled(&self) -> bool {
        self.spoof_canvas
    }
    
    /// Check if WebGL protection is enabled
    pub fn is_webgl_enabled(&self) -> bool {
        self.spoof_webgl
    }
    
    /// Check if font protection is enabled
    pub fn is_fonts_enabled(&self) -> bool {
        self.spoof_fonts
    }
    
    /// Build miscellaneous protection script based on settings
    fn build_misc_protection_script(&self) -> String {
        let mut script = String::from("(function() {\n'use strict';\n\n");
        
        // Screen resolution spoofing
        if self.spoof_screen {
            script.push_str(r#"
Object.defineProperty(window.screen, 'width', { get: () => 1920, configurable: false });
Object.defineProperty(window.screen, 'height', { get: () => 1080, configurable: false });
Object.defineProperty(window.screen, 'availWidth', { get: () => 1920, configurable: false });
Object.defineProperty(window.screen, 'availHeight', { get: () => 1040, configurable: false });
Object.defineProperty(window.screen, 'colorDepth', { get: () => 24, configurable: false });
Object.defineProperty(window, 'devicePixelRatio', { get: () => 1, configurable: false });
"#);
        }
        
        // Timezone spoofing
        if self.spoof_timezone {
            script.push_str(r#"
Date.prototype.getTimezoneOffset = function() { return 0; };
const origDateTimeFormat = Intl.DateTimeFormat;
Intl.DateTimeFormat = function(...args) {
    if (args[1]) args[1].timeZone = 'UTC';
    return new origDateTimeFormat(...args);
};
"#);
        }
        
        // Language spoofing
        if self.spoof_language {
            script.push_str(r#"
Object.defineProperty(navigator, 'language', { get: () => 'en-US', configurable: false });
Object.defineProperty(navigator, 'languages', { get: () => ['en-US', 'en'], configurable: false });
"#);
        }
        
        // Hardware spoofing
        if self.spoof_hardware {
            script.push_str(r#"
Object.defineProperty(navigator, 'hardwareConcurrency', { get: () => 4, configurable: false });
Object.defineProperty(navigator, 'platform', { get: () => 'Win32', configurable: false });
"#);
        }
        
        // Battery API blocking
        if self.block_battery_api {
            script.push_str(r#"
if ('getBattery' in navigator) {
    navigator.getBattery = () => Promise.reject(new Error('Battery API blocked'));
}
"#);
        }
        
        // Sensor API blocking
        if self.block_sensor_apis {
            script.push_str(r#"
window.DeviceMotionEvent = undefined;
window.DeviceOrientationEvent = undefined;
window.DeviceOrientationAbsoluteEvent = undefined;
"#);
        }
        
        // Gamepad API blocking
        if self.block_gamepad_api {
            script.push_str(r#"
if ('getGamepads' in navigator) {
    navigator.getGamepads = () => [];
}
"#);
        }
        
        // Timing noise
        if self.add_timing_noise {
            script.push_str(r#"
const origNow = performance.now;
const timingNoise = Math.random() * 0.5;
performance.now = function() {
    return Math.floor(origNow.call(performance) + timingNoise);
};
"#);
        }
        
        // WebRTC blocking (extra layer)
        if self.block_webrtc {
            script.push_str(r#"
window.RTCPeerConnection = undefined;
window.webkitRTCPeerConnection = undefined;
window.mozRTCPeerConnection = undefined;
"#);
        }
        
        script.push_str("\nconsole.log('[vloc] Privacy protections active');\n})();");
        script
    }
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self::new()
    }
}
