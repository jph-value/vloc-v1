# Browser Architecture - How It Works

## Overview

This is a **multi-process browser** where:
1. **One main process** runs the GTK UI
2. **Multiple tab processes** run automatically (one per tab)

## Process Model

```
Main Process (secure-browser)
│
├─ Spawns → Tab Process 1 (tab-process)
│           └─ Runs WebKit renderer
│
├─ Spawns → Tab Process 2 (tab-process)  
│           └─ Runs WebKit renderer
│
└─ Spawns → Tab Process N (tab-process)
            └─ Runs WebKit renderer
```

## How Tab Spawning Works

When you click the `+` button to create a tab:

1. **Main process** calls `TabManager::create_tab()`
2. Creates a Unix socket at `/tmp/secure-browser-tab-N.sock`
3. **Spawns** `tab-process` binary with:
   - `--socket /tmp/secure-browser-tab-N.sock`
   - `--tab-id <UUID>`
4. **Tab process**:
   - Applies sandbox (namespaces, seccomp, etc.)
   - Binds to the Unix socket
   - Initializes GTK and WebKit
   - Waits for commands from main process
5. **Main process** connects to the socket
6. **Communication** begins via IPC (JSON over Unix socket)

## You DON'T Need To

- ❌ Run `tab-process` manually
- ❌ Start multiple processes yourself
- ❌ Configure IPC manually

## You ONLY Need To

- ✅ Run `cargo run` (or `./run.sh` or `./target/release/secure-browser`)
- ✅ Click `+` to create tabs
- ✅ Tab processes spawn automatically!

## Running

```bash
# Method 1: Cargo (builds if needed)
cargo run

# Method 2: Script (checks deps, builds, runs)
./run.sh

# Method 3: Direct binary
./target/release/secure-browser
```

## Current Status

### ✅ Working
- Main browser window opens
- Tab processes spawn automatically
- IPC communication works
- WebKit rendering functional
- Multiple tabs supported
- Navigation controls work

### ⚠️ Known Issues
1. **First tab race condition**: Initial tab may fail (click `+` to create another)
2. **User namespace warning**: Sandbox works but with limited isolation (enable with `sudo sysctl -w kernel.unprivileged_userns_clone=1`)

### 🔧 To Test

1. Start browser: `cargo run`
2. Window opens (may show empty if first tab failed)
3. Click `+` button → New tab appears
4. Type URL (e.g., `example.com`) → Press Enter
5. Page loads in WebKit view
6. Create more tabs → Multiple sandboxed processes
7. Switch between tabs → Click tab buttons
8. Navigate → Use back/forward/reload buttons

## Verification

Check that tab processes are running:
```bash
ps aux | grep tab-process
```

You should see one `tab-process` for each open tab.

Check sockets:
```bash
ls -la /tmp/secure-browser-tab-*.sock
```

Each tab has its own socket.

## Architecture Benefits

1. **Security**: Each tab isolated in separate process
2. **Stability**: One tab crash doesn't kill browser
3. **Sandboxing**: Each tab runs with minimal privileges
4. **Scalability**: Add tabs without affecting others
5. **Clean IPC**: Unix sockets are fast and secure

## Files Involved

- `src/main.rs` - Main browser UI (GTK window, tab bar)
- `src/tab_manager.rs` - Spawns and manages tab processes
- `src/tab_process/main.rs` - Tab process entry point
- `src/tab_process/webkit_view.rs` - WebKit integration
- `src/ipc.rs` - Communication protocol
- `src/sandbox.rs` - Linux sandboxing (namespaces, seccomp)

## Summary

**You run ONE command (`cargo run`), and the browser handles EVERYTHING else automatically.**

The tab-process binary exists solely to be spawned by the main browser. You never run it directly.
