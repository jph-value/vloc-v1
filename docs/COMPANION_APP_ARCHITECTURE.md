# Companion App Architecture

## Overview

vloc browser is designed to work with **local companion applications** that enhance privacy and security without requiring network infrastructure or cloud services. This approach ensures complete user control and offline operation.

## Why Companion Apps?

### Design Philosophy
- **No Network Dependencies**: Everything runs locally on your machine
- **User Control**: You own your data, processing, and analysis
- **Offline Operation**: Works without internet connection
- **Process Isolation**: Apps run separate from browser for security
- **Machine Learning**: Local ML models for threat detection
- **Extensibility**: Add new features without modifying browser

### Advantages Over Browser Extensions
- **Better Security**: Stronger isolation model
- **No WebExtension API Surface**: Fewer attack vectors
- **System-Level Access**: Can monitor processes, network, file system
- **Language Flexibility**: Write in Python, Rust, Node.js, etc.
- **Machine Learning**: Use full ML frameworks (TensorFlow, PyTorch)
- **No Permissions Popup**: User explicitly launches companion app

## Architecture

### IPC Communication Layer

**Transport**: Unix Domain Sockets  
**Location**: `/tmp/vloc-browser-{pid}.sock`  
**Protocol**: JSON-based message passing  
**Security**: File permissions restrict access to user only

```
┌─────────────────────────────────────────────────────┐
│                vloc Browser                         │
│  ┌─────────────┐  ┌──────────────┐  ┌────────────┐ │
│  │   Tab 1     │  │    Tab 2     │  │   Tab 3    │ │
│  │ Privacy: 🟢 │  │  Privacy: 🟡 │  │ Privacy: 🔴│ │
│  └─────────────┘  └──────────────┘  └────────────┘ │
│         │                 │                 │        │
│  ┌──────────────────────────────────────────────┐   │
│  │          IPC Communication Layer            │   │
│  │      (Unix Domain Socket Server)            │   │
│  └──────────────────────────────────────────────┘   │
│                       │                              │
└───────────────────────┼──────────────────────────────┘
                        │ /tmp/vloc-browser-{pid}.sock
           ┌────────────┴────────────┬────────────────┐
           │                         │                │
   ┌───────▼────────┐      ┌────────▼───────┐  ┌────▼────────┐
   │ Privacy Monitor│      │ Process Guardian│  │  ML Detector│
   │  (Python App)  │      │   (Rust App)    │  │ (Python ML) │
   └────────────────┘      └─────────────────┘  └─────────────┘
         Companion Apps Running Locally
```

### Message Protocol

**Request Format**:
```json
{
  "action": "get_tabs",
  "params": {
    "include_privacy": true,
    "include_network_log": false
  },
  "request_id": "uuid-here"
}
```

**Response Format**:
```json
{
  "status": "success",
  "request_id": "uuid-here",
  "data": {
    "tabs": [
      {
        "id": "tab-uuid",
        "url": "https://example.com",
        "privacy_mode": "Maximum",
        "tracking_detected": false,
        "fingerprint_attempts": 0
      }
    ]
  }
}
```

**Event Stream** (Subscription-based):
```json
{
  "event": "tracking_detected",
  "tab_id": "tab-uuid",
  "timestamp": 1701234567,
  "details": {
    "type": "third_party_cookie",
    "domain": "tracker.com",
    "blocked": true
  }
}
```

## Planned Companion Apps

### 1. Privacy Monitor

**Purpose**: Real-time tracking and fingerprinting detection

**Features**:
- Network request monitoring (local only)
- Cookie and storage analysis
- Fingerprinting attempt detection
- Privacy score per site
- Generates detailed reports
- Visual alerts for tracking

**Tech Stack**: Python + TKinter/GTK  
**ML Models**: None (rule-based initially)

**Example Output**:
```
=== Privacy Monitor ===
Active Tabs: 3

Tab: example.com
  Privacy Mode: Maximum
  Tracking Blocked: 12 requests
  Cookies: 0 (ephemeral mode)
  Fingerprinting: 2 attempts (blocked)
  Privacy Score: 8.5/10

Tab: news.com  
  Privacy Mode: Medium
  ⚠️  Warning: 3rd-party trackers detected!
  Cookies: 5 (analytics.com, ads.net)
  Privacy Score: 4.0/10
```

### 2. ML-Based Threat Detector

**Purpose**: Local machine learning for phishing/malware detection

**Features**:
- Analyzes page content locally
- Phishing detection (URLs, forms, SSL)
- Malicious JavaScript detection
- Pattern recognition for tracking scripts
- Behavioral analysis of websites
- **All processing happens offline**

**Tech Stack**: Python + scikit-learn/TensorFlow  
**ML Models**:
- Phishing classifier (trained on public datasets)
- JavaScript malware detector
- Tracker pattern recognizer
- Anomaly detection for unusual behavior

**Example**:
```python
# Companion app requests page analysis
analysis = {
    "action": "analyze_content",
    "tab_id": "uuid",
    "include_dom": True,
    "include_scripts": True
}

# Browser sends page snapshot
# ML model processes locally
# Returns threat assessment
result = {
    "phishing_score": 0.85,  # 85% confidence
    "malicious_scripts": 2,
    "recommendations": [
        "Page shows phishing indicators",
        "Suspicious form asking for credentials",
        "SSL certificate mismatch"
    ]
}
```

### 3. Process Guardian

**Purpose**: Enhanced process monitoring and sandboxing

**Features**:
- Real-time process monitoring (extends built-in scanner)
- Automatic termination of suspicious processes
- Resource usage limits per tab
- Sandbox enforcement
- Integrity checking
- Memory protection

**Tech Stack**: Rust (for performance)

**Capabilities**:
- Monitor `/proc` filesystem
- Terminate rouge processes
- cgroup-based resource limits
- seccomp filter enforcement
- File system access control

### 4. Data Feed Analyzer

**Purpose**: Monitor data pipelines for exfiltration

**Features**:
- WebSocket monitoring
- Fetch/XHR tracking
- Detects data exfiltration patterns
- Analyzes request payloads
- Local-only analysis (no external calls)

**Tech Stack**: Node.js or Rust

**Detection Examples**:
- Unusual data uploads (large payloads)
- Frequent beaconing to tracking servers
- WebSocket connections to suspicious domains
- POST requests with PII data
- Canvas/WebGL data being sent

## IPC API Specification

### Core Commands

#### `get_tabs`
List all open tabs with privacy information.

**Request**:
```json
{
  "action": "get_tabs",
  "params": {
    "include_privacy": true,
    "include_network_log": false,
    "include_storage": false
  }
}
```

**Response**:
```json
{
  "status": "success",
  "data": {
    "tabs": [
      {
        "id": "uuid",
        "url": "https://example.com",
        "title": "Example Domain",
        "privacy_mode": "Maximum",
        "privacy_settings": {
          "block_webrtc": true,
          "spoof_canvas": true,
          ...
        },
        "created_at": 1701234567,
        "last_navigation": 1701234590
      }
    ]
  }
}
```

#### `get_privacy_mode`
Get privacy settings for a specific tab.

#### `get_processes`
List all browser-related processes (uses existing process scanner).

#### `get_network_log`
Get recent network requests for a tab.

**Response**:
```json
{
  "status": "success",
  "data": {
    "requests": [
      {
        "url": "https://tracker.com/pixel.gif",
        "method": "GET",
        "type": "image",
        "blocked": true,
        "reason": "third_party_tracker",
        "timestamp": 1701234567
      }
    ]
  }
}
```

#### `get_storage_snapshot`
Get current cookies and localStorage for a tab.

#### `subscribe_events`
Subscribe to real-time events from the browser.

**Request**:
```json
{
  "action": "subscribe_events",
  "params": {
    "events": [
      "tracking_detected",
      "fingerprint_attempt",
      "new_tab",
      "privacy_mode_changed"
    ]
  }
}
```

**Events**:
- `tracking_detected` - Third-party tracker blocked
- `fingerprint_attempt` - Canvas/WebGL fingerprinting detected
- `new_tab` - New tab created
- `tab_closed` - Tab closed
- `privacy_mode_changed` - User changed tab privacy mode
- `suspicious_process` - Process scanner found suspicious process
- `network_activity` - New network request

#### `analyze_content`
Send page content for local ML analysis (for threat detector app).

### Security Considerations

**Authentication**: Socket file permissions (0600, user-only)  
**Authorization**: Whitelist of allowed companion app binaries  
**Rate Limiting**: Prevent DoS by malicious local apps  
**Data Sanitization**: Validate all incoming JSON  
**Sandboxing**: Companion apps can't modify browser internals  

## Development Workflow

### Creating a Companion App

1. **Choose Your Language**  
   Python, Rust, Node.js, or any language with Unix socket support

2. **Connect to Browser**  
   ```python
   import socket, json
   
   sock = socket.socket(socket.AF_UNIX)
   sock.connect('/tmp/vloc-browser-{pid}.sock')
   ```

3. **Send Commands**  
   ```python
   request = json.dumps({
       "action": "get_tabs",
       "params": {"include_privacy": True}
   })
   sock.send(request.encode())
   ```

4. **Receive Response**  
   ```python
   response = json.loads(sock.recv(4096))
   print(response['data']['tabs'])
   ```

5. **Subscribe to Events** (optional)  
   ```python
   subscribe = json.dumps({
       "action": "subscribe_events",
       "params": {"events": ["tracking_detected"]}
   })
   sock.send(subscribe.encode())
   
   while True:
       event = json.loads(sock.recv(4096))
       print(f"Event: {event['event']}")
   ```

### Example: Simple Privacy Monitor

```python
#!/usr/bin/env python3
import socket
import json
import time

class PrivacyMonitor:
    def __init__(self, browser_pid):
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.connect(f'/tmp/vloc-browser-{browser_pid}.sock')
    
    def get_tab_privacy_score(self, tab_id):
        # Get network log
        request = {
            "action": "get_network_log",
            "params": {"tab_id": tab_id, "since": int(time.time()) - 3600}
        }
        self.sock.send(json.dumps(request).encode())
        response = json.loads(self.sock.recv(8192))
        
        # Calculate score
        blocked = sum(1 for r in response['data']['requests'] if r['blocked'])
        total = len(response['data']['requests'])
        
        if total == 0:
            return 10.0
        
        return (blocked / total) * 10.0
    
    def monitor_all_tabs(self):
        while True:
            # Get all tabs
            self.sock.send(json.dumps({"action": "get_tabs"}).encode())
            tabs = json.loads(self.sock.recv(8192))['data']['tabs']
            
            print(f"\n=== Privacy Monitor ({time.strftime('%H:%M:%S')}) ===")
            for tab in tabs:
                score = self.get_tab_privacy_score(tab['id'])
                print(f"Tab: {tab['url'][:40]}")
                print(f"  Mode: {tab['privacy_mode']}")
                print(f"  Score: {score:.1f}/10")
            
            time.sleep(5)

if __name__ == "__main__":
    import sys
    if len(sys.argv) < 2:
        print("Usage: privacy_monitor.py <browser_pid>")
        sys.exit(1)
    
    monitor = PrivacyMonitor(sys.argv[1])
    monitor.monitor_all_tabs()
```

## Companion App SDK (Planned)

### Python SDK

```python
from vloc_sdk import VlocBrowser

# High-level API
browser = VlocBrowser.connect()

# Get tabs
for tab in browser.tabs:
    print(f"{tab.url}: {tab.privacy_mode}")
    
# Subscribe to events
@browser.on('tracking_detected')
def handle_tracking(event):
    print(f"Tracker blocked on {event.tab.url}")

browser.start_event_loop()
```

### Rust SDK

```rust
use vloc_sdk::Browser;

#[tokio::main]
async fn main() {
    let browser = Browser::connect().await?;
    
    // Get tabs
    let tabs = browser.tabs().await?;
    for tab in tabs {
        println!("{}: {}", tab.url, tab.privacy_mode);
    }
    
    // Subscribe to events
    browser.on_event("tracking_detected", |event| {
        println!("Tracker blocked: {:?}", event);
    }).await;
}
```

## Testing & Development

### Test Environment

1. Build browser with IPC enabled
2. Run browser: `./secure-browser --ipc-socket=/tmp/test.sock`
3. Connect companion app to test socket
4. Use provided test scripts to verify functionality

### Test Companion Apps

Example test apps will be provided in:
- `examples/python/privacy_monitor.py`
- `examples/rust/process_guardian/`
- `examples/nodejs/data_analyzer.js`

## Future Enhancements

### Phase 1 (Immediate)
- IPC protocol implementation
- Basic Python SDK
- Privacy Monitor example app
- Event subscription system

### Phase 2 (Next Month)
- Full Python SDK
- Rust SDK
- Process Guardian app
- ML threat detector skeleton

### Phase 3 (Next Quarter)
- Node.js SDK
- Advanced ML models (phishing, malware)
- Data feed analyzer
- Community contributed apps

### Phase 4 (6-12 Months)
- Companion app marketplace (local packages)
- Sandboxing for companion apps
- Advanced ML models
- Cross-platform support (Windows, macOS sockets)

## Security Model

### Threat Model

**Threats We Protect Against**:
- Malicious websites attacking browser
- Tracking and fingerprinting
- Data exfiltration
- Process-level attacks

**Threats Companion Apps Can Introduce**:
- Malicious companion app reading browser data
- DoS attacks via IPC flooding
- Data leaks from poorly coded apps

**Mitigations**:
- Socket file permissions (0600)
- Rate limiting on IPC
- Whitelist of trusted companion app binaries
- User explicitly launches companion apps
- No automatic app installation
- Companion apps can't modify browser state without user approval

### Privacy Guarantees

- Companion apps run locally (no cloud)
- User has full control (explicit launch)
- No automatic data sharing
- Companion apps can't bypass privacy settings
- All ML processing happens offline
- No telemetry or analytics

## Comparison to Browser Extensions

| Feature | Browser Extensions | Companion Apps |
|---------|-------------------|----------------|
| Installation | Automatic, from marketplace | Manual, user choice |
| Language | JavaScript only | Any language |
| Isolation | Same process | Separate process |
| Permissions | Complex API permissions | Simple IPC access |
| Attack Surface | Large (WebExtension API) | Small (IPC only) |
| System Access | Limited | Full (with user permission) |
| ML Capabilities | Limited (WASM) | Full (native frameworks) |
| Resource Usage | Shares browser memory | Independent |

## Conclusion

Companion apps provide a secure, flexible, and privacy-respecting way to extend vloc browser without the pitfalls of traditional browser extensions. By keeping all processing local and giving users full control, we maintain our privacy-first philosophy while enabling powerful features.

**Next Steps**:
1. Review this architecture document
2. Implement IPC communication layer
3. Build Python SDK
4. Create Privacy Monitor example app
5. Community feedback and iteration
