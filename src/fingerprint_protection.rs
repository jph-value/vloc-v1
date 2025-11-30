// Fingerprinting Protection Module
// JavaScript injection to prevent browser fingerprinting
// Conditional injection based on PrivacySettings

use crate::privacy_settings::PrivacySettings;

/// Canvas fingerprinting protection - adds noise to make each session unique
pub fn get_canvas_protection_script() -> &'static str {
    r#"
(function() {
    'use strict';
    
    // Generate session-specific noise seed (changes per session)
    const NOISE_SEED = Math.random() * 1000;
    
    // Override HTMLCanvasElement.toDataURL to add noise
    const originalToDataURL = HTMLCanvasElement.prototype.toDataURL;
    HTMLCanvasElement.prototype.toDataURL = function(type) {
        const ctx = this.getContext('2d');
        if (ctx) {
            const imageData = ctx.getImageData(0, 0, this.width, this.height);
            const data = imageData.data;
            
            // Add subtle random noise to break fingerprinting
            for (let i = 0; i < data.length; i += 4) {
                const noise = (Math.sin(i + NOISE_SEED) * 127 + 128) % 2;
                data[i] = (data[i] + noise) % 256;     // R
                data[i+1] = (data[i+1] + noise) % 256; // G
                data[i+2] = (data[i+2] + noise) % 256; // B
            }
            
            ctx.putImageData(imageData, 0, 0);
        }
        
        return originalToDataURL.call(this, type);
    };
    
    // Override toBlob similarly
    const originalToBlob = HTMLCanvasElement.prototype.toBlob;
    HTMLCanvasElement.prototype.toBlob = function(callback, type, quality) {
        const ctx = this.getContext('2d');
        if (ctx) {
            const imageData = ctx.getImageData(0, 0, this.width, this.height);
            const data = imageData.data;
            
            for (let i = 0; i < data.length; i += 4) {
                const noise = (Math.sin(i + NOISE_SEED) * 127 + 128) % 2;
                data[i] = (data[i] + noise) % 256;
                data[i+1] = (data[i+1] + noise) % 256;
                data[i+2] = (data[i+2] + noise) % 256;
            }
            
            ctx.putImageData(imageData, 0, 0);
        }
        
        return originalToBlob.call(this, callback, type, quality);
    };
    
    console.log('[vloc] Canvas fingerprinting protection active');
})();
"#
}

/// WebGL fingerprinting protection - spoofs GPU info
pub fn get_webgl_protection_script() -> &'static str {
    r#"
(function() {
    'use strict';
    
    // Standard spoofed values (generic Intel GPU)
    const SPOOFED_VENDOR = 'Intel Inc.';
    const SPOOFED_RENDERER = 'Intel Iris OpenGL Engine';
    
    // Proxy getParameter to intercept GPU queries
    const getParameterProxyHandler = {
        apply: function(target, thisArg, args) {
            const parameter = args[0];
            
            // Intercept GPU vendor/renderer queries
            if (parameter === 37445) {  // UNMASKED_VENDOR_WEBGL
                return SPOOFED_VENDOR;
            }
            if (parameter === 37446) {  // UNMASKED_RENDERER_WEBGL
                return SPOOFED_RENDERER;
            }
            
            return Reflect.apply(target, thisArg, args);
        }
    };
    
    // Proxy WebGL getParameter
    if (typeof WebGLRenderingContext !== 'undefined') {
        const originalGetParameter = WebGLRenderingContext.prototype.getParameter;
        WebGLRenderingContext.prototype.getParameter = new Proxy(
            originalGetParameter,
            getParameterProxyHandler
        );
    }
    
    // Also proxy WebGL2
    if (typeof WebGL2RenderingContext !== 'undefined') {
        const originalGetParameter2 = WebGL2RenderingContext.prototype.getParameter;
        WebGL2RenderingContext.prototype.getParameter = new Proxy(
            originalGetParameter2,
            getParameterProxyHandler
        );
    }
    
    // Block WEBGL_debug_renderer_info extension
    if (typeof WebGLRenderingContext !== 'undefined') {
        const originalGetExtension = WebGLRenderingContext.prototype.getExtension;
        WebGLRenderingContext.prototype.getExtension = function(name) {
            if (name === 'WEBGL_debug_renderer_info') {
                return null;  // Block this extension entirely
            }
            return originalGetExtension.call(this, name);
        };
    }
    
    console.log('[vloc] WebGL fingerprinting protection active');
})();
"#
}

/// Font enumeration protection - limits detectable fonts
pub fn get_font_protection_script() -> &'static str {
    r#"
(function() {
    'use strict';
    
    // Web-safe fonts only (standard across all systems)
    const SAFE_FONTS = [
        'Arial', 'Arial Black', 'Comic Sans MS', 'Courier New',
        'Georgia', 'Impact', 'Times New Roman', 'Trebuchet MS',
        'Verdana', 'monospace', 'sans-serif', 'serif'
    ];
    
    // Override measureText to return consistent metrics
    const originalMeasureText = CanvasRenderingContext2D.prototype.measureText;
    CanvasRenderingContext2D.prototype.measureText = function(text) {
        const currentFont = this.font;
        
        // Parse font family from font string
        const fontFamilyMatch = currentFont.match(/['"]([^'"]+)['"]/);
        if (fontFamilyMatch) {
            const requestedFont = fontFamilyMatch[1];
            
            // If not in safe list, substitute with Arial
            if (!SAFE_FONTS.some(safe => requestedFont.includes(safe))) {
                this.font = currentFont.replace(requestedFont, 'Arial');
            }
        }
        
        return originalMeasureText.call(this, text);
    };
    
    console.log('[vloc] Font enumeration protection active');
})();
"#
}

/// Comprehensive fingerprinting protections (screen, timezone, hardware, etc.)
pub fn get_misc_protection_script() -> &'static str {
    r#"
(function() {
    'use strict';
    
    // 1. Standardize screen resolution (most common: 1920x1080)
    Object.defineProperty(window.screen, 'width', {
        get: () => 1920,
        configurable: false
    });
    Object.defineProperty(window.screen, 'height', {
        get: () => 1080,
        configurable: false
    });
    Object.defineProperty(window.screen, 'availWidth', {
        get: () => 1920,
        configurable: false
    });
    Object.defineProperty(window.screen, 'availHeight', {
        get: () => 1040,  // Account for taskbar
        configurable: false
    });
    Object.defineProperty(window.screen, 'colorDepth', {
        get: () => 24,
        configurable: false
    });
    Object.defineProperty(window, 'devicePixelRatio', {
        get: () => 1,
        configurable: false
    });
    
    // 2. Mask CPU cores (report 4, most common)
    Object.defineProperty(navigator, 'hardwareConcurrency', {
        get: () => 4,
        configurable: false
    });
    
    // 3. Spoof timezone to UTC
    const originalGetTimezoneOffset = Date.prototype.getTimezoneOffset;
    Date.prototype.getTimezoneOffset = function() {
        return 0;  // UTC offset
    };
    
    // Also override Intl.DateTimeFormat
    const originalDateTimeFormat = Intl.DateTimeFormat;
    Intl.DateTimeFormat = function(...args) {
        if (args[1]) {
            args[1].timeZone = 'UTC';
        }
        return new originalDateTimeFormat(...args);
    };
    
    // 4. Standardize language (en-US most common)
    Object.defineProperty(navigator, 'language', {
        get: () => 'en-US',
        configurable: false
    });
    Object.defineProperty(navigator, 'languages', {
        get: () => ['en-US', 'en'],
        configurable: false
    });
    
    // 5. Block battery API (privacy leak)
    if ('getBattery' in navigator) {
        navigator.getBattery = () => Promise.reject(new Error('Battery API blocked for privacy'));
    }
    
    // 6. Block sensor APIs (motion/orientation tracking)
    window.DeviceMotionEvent = undefined;
    window.DeviceOrientationEvent = undefined;
    window.DeviceOrientationAbsoluteEvent = undefined;
    
    // 7. Block gamepad API
    if ('getGamepads' in navigator) {
        navigator.getGamepads = () => [];
    }
    
    // 8. Add timing noise (prevent timing attacks)
    const originalNow = performance.now;
    const TIMING_NOISE = Math.random() * 0.5;
    performance.now = function() {
        return Math.floor(originalNow.call(performance) + TIMING_NOISE);
    };
    
    // 9. Block WebRTC if it somehow got through
    if (window.RTCPeerConnection) {
        window.RTCPeerConnection = undefined;
    }
    if (window.webkitRTCPeerConnection) {
        window.webkitRTCPeerConnection = undefined;
    }
    if (window.mozRTCPeerConnection) {
        window.mozRTCPeerConnection = undefined;
    }
    
    // 10. Spoof platform
    Object.defineProperty(navigator, 'platform', {
        get: () => 'Win32',
        configurable: false
    });
    
    console.log('[vloc] Comprehensive fingerprinting protection active');
})();
"#
}

/// Inject fingerprinting protections based on PrivacySettings
pub fn inject_protections(webview: &webkit2gtk::WebView, settings: &PrivacySettings) {
    use webkit2gtk::{WebViewExt, UserContentManagerExt, UserScript, UserScriptInjectionTime, UserContentInjectedFrames};
    
    if let Some(content_manager) = webview.user_content_manager() {
        let mut scripts = Vec::new();
        
        // Conditionally add protections based on settings
        if settings.spoof_canvas {
            scripts.push(("canvas", get_canvas_protection_script()));
        }
        
        if settings.spoof_webgl {
            scripts.push(("webgl", get_webgl_protection_script()));
        }
        
        if settings.spoof_fonts {
            scripts.push(("fonts", get_font_protection_script()));
        }
        
        // Build custom misc protection based on settings
        let misc_script = build_misc_protection(settings);
        if !misc_script.is_empty() {
            scripts.push(("misc", misc_script));
        }
        
        // Inject all enabled protections
        for (name, script_content) in scripts {
            let script = UserScript::new(
                script_content,
                UserContentInjectedFrames::TopFrame,
                UserScriptInjectionTime::Start,
                &[],
                &[]
            );
            content_manager.add_script(&script);
            tracing::debug!("🛡️ Injected {} protection (mode: {})", name, settings.mode.name());
        }
        
        tracing::info!("🛡️ Privacy protections active: {} {}", 
            settings.mode.color(), settings.mode.name());
    } else {
        tracing::warn!("⚠️ Could not get UserContentManager for fingerprinting protection");
    }
}

/// Legacy function for backwards compatibility (uses maximum privacy)
pub fn inject_all_protections(webview: &webkit2gtk::WebView) {
    inject_protections(webview, &PrivacySettings::maximum_privacy());
}

/// Build miscellaneous protections based on settings
fn build_misc_protection(settings: &PrivacySettings) -> &'static str {
    // For now, return full script if any misc protection is enabled
    // TODO: Make this truly conditional
    if settings.spoof_screen || settings.spoof_timezone || settings.spoof_language 
        || settings.spoof_hardware || settings.block_battery_api 
        || settings.block_sensor_apis || settings.block_gamepad_api 
        || settings.add_timing_noise {
        get_misc_protection_script()
    } else {
        ""
    }
}
