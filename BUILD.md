# Building Secure Browser

## Prerequisites

### Ubuntu/Debian
```bash
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    pkg-config \
    libgtk-4-dev \
    libwebkit2gtk-4.1-dev \
    libsoup-3.0-dev \
    libjavascriptcoregtk-4.1-dev
```

### Fedora/RHEL
```bash
sudo dnf install -y \
    gcc \
    pkg-config \
    gtk4-devel \
    webkit2gtk4.1-devel \
    libsoup3-devel
```

### Arch Linux
```bash
sudo pacman -S \
    base-devel \
    gtk4 \
    webkit2gtk-4.1
```

## Rust Toolchain

Make sure you have Rust installed:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

## Building

### Development Build
```bash
cargo build
```

### Release Build (Optimized)
```bash
cargo build --release
```

The binaries will be in:
- Main process: `target/release/secure-browser`
- Tab process: `target/release/tab-process`

## Running

### Basic Run
```bash
cargo run
```

### With Logging
```bash
RUST_LOG=debug cargo run
```

### Without Sandbox (for debugging)
You can disable sandboxing for testing:
```bash
# The main process will pass --no-sandbox to tab processes
# This is handled automatically when needed
cargo run
```

## Sandboxing Notes

### User Namespaces

For full sandboxing, user namespaces must be enabled:

```bash
# Check if user namespaces are enabled
cat /proc/sys/kernel/unprivileged_userns_clone

# If it returns 0, enable it:
sudo sysctl -w kernel.unprivileged_userns_clone=1

# To make it permanent:
echo "kernel.unprivileged_userns_clone=1" | sudo tee -a /etc/sysctl.conf
```

### Testing Sandbox

To verify the sandbox is working:

1. Run the browser with debug logging:
   ```bash
   RUST_LOG=debug cargo run
   ```

2. Look for log messages like:
   - "Applying sandbox..."
   - "Sandbox applied successfully"
   - "Unsharing namespaces"

3. Check that tab processes are isolated:
   ```bash
   # In another terminal, while browser is running
   ps aux | grep tab-process
   ```

### Common Issues

**Issue**: "Failed to unshare namespaces: Operation not permitted"
**Solution**: Enable user namespaces (see above)

**Issue**: "Failed to apply seccomp filter"
**Solution**: This may happen on older kernels. The browser will continue with limited sandboxing.

**Issue**: GTK/WebKit errors
**Solution**: Make sure all development libraries are installed (see Prerequisites)

## Development

### Running Tests
```bash
cargo test
```

### Checking Code
```bash
cargo clippy
cargo fmt --check
```

### Clean Build
```bash
cargo clean
cargo build --release
```

## Architecture

The browser consists of two binaries:

1. **secure-browser** - Main UI process
   - Manages GTK4 window
   - Handles tab bar and navigation
   - Spawns and manages tab processes
   - Coordinates IPC

2. **tab-process** - Sandboxed renderer
   - Runs WebKit2GTK
   - Isolated in separate namespaces
   - Restricted syscalls via seccomp
   - Communicates via Unix sockets

Each tab runs in its own `tab-process`, providing process-level isolation.
