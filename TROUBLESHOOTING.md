# Troubleshooting Guide

## Common Issues and Solutions

### Build Issues

#### Issue: GTK4/WebKit2GTK not found
```
error: failed to run custom build command for `gtk4-sys`
```

**Solution**: Install development libraries
```bash
# Ubuntu/Debian
sudo apt-get install libgtk-4-dev libwebkit2gtk-4.1-dev

# Fedora
sudo dnf install gtk4-devel webkit2gtk4.1-devel

# Arch
sudo pacman -S gtk4 webkit2gtk-4.1
```

#### Issue: Pkg-config errors
```
Could not find pkg-config
```

**Solution**: Install pkg-config
```bash
# Ubuntu/Debian
sudo apt-get install pkg-config

# Fedora
sudo dnf install pkg-config

# Arch
sudo pacman -S pkg-config
```

### Runtime Issues

#### Issue: "Failed to unshare namespaces: Operation not permitted"

**Cause**: User namespaces are disabled on your system.

**Solution 1** (Recommended): Enable user namespaces
```bash
# Check current setting
cat /proc/sys/kernel/unprivileged_userns_clone

# Enable temporarily
sudo sysctl -w kernel.unprivileged_userns_clone=1

# Enable permanently
echo "kernel.unprivileged_userns_clone=1" | sudo tee -a /etc/sysctl.conf
sudo sysctl -p
```

**Solution 2**: Run without full sandboxing (less secure)
```bash
# The browser will automatically fall back to limited sandboxing
# Just run normally - it will warn but continue
cargo run
```

#### Issue: "Failed to apply seccomp filter"

**Cause**: Seccomp-bpf not supported on your kernel (very old kernels).

**Effect**: Browser continues with limited sandboxing.

**Solution**: Update your kernel to a recent version (4.14+).

#### Issue: Tab process crashes immediately

**Symptoms**: Tabs open but close immediately, no content shown.

**Debugging**:
```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Check for errors in log output
# Look for "Tab process" messages
```

**Common causes**:
1. **WebKit2GTK not installed**: Install webkit2gtk-4.1
2. **Display not available**: Set DISPLAY environment variable
3. **Permissions issue**: Check /tmp directory is writable

#### Issue: "Failed to connect to tab process socket"

**Cause**: Socket communication failed between main and tab process.

**Debugging**:
```bash
# Check if socket files are being created
ls -la /tmp/secure-browser-tab-*.sock

# Check permissions
ls -la /tmp/

# Try removing old sockets
rm -f /tmp/secure-browser-tab-*.sock
```

**Solution**: Ensure /tmp is writable and not mounted with noexec.

#### Issue: Blank white window, no tabs

**Cause**: GTK4 initialization issue or tab creation failure.

**Debugging**:
```bash
# Run with maximum logging
RUST_LOG=trace cargo run

# Check GTK version
gtk4-demo --version

# Try with GTK debugging
GTK_DEBUG=all cargo run
```

### Display Issues

#### Issue: "Cannot open display"

**Cause**: X11/Wayland display server not available.

**Solution**: Set DISPLAY variable
```bash
# For X11
export DISPLAY=:0

# For Wayland (if using)
export WAYLAND_DISPLAY=wayland-0
```

#### Issue: Tabs render but content is blurry/wrong size

**Cause**: HiDPI scaling issue.

**Solution**: Set GDK scale
```bash
# Force scale factor
GDK_SCALE=1 cargo run

# Or for HiDPI
GDK_SCALE=2 cargo run
```

### Performance Issues

#### Issue: Browser is slow/laggy

**Possible causes**:
1. **Too many tabs**: Each tab is a separate process
2. **Resource limits too low**: Increase in sandbox config
3. **Debug build**: Use release build

**Solutions**:
```bash
# Use release build (much faster)
cargo build --release
./target/release/secure-browser

# Close unused tabs

# Increase resource limits (edit src/sandbox.rs)
max_memory: 4 * 1024 * 1024 * 1024, // 4GB instead of 2GB
```

#### Issue: High memory usage

**Cause**: Each tab is a full WebKit process.

**Expected**: 100-300MB per tab is normal.

**Solution**: Close tabs you're not using.

### Network Issues

#### Issue: Cannot load web pages

**Debugging**:
```bash
# Check if network is working
ping google.com

# Run with debug logging
RUST_LOG=debug cargo run

# Check if tab process has network access
ps aux | grep tab-process
# Get PID, then:
sudo nsenter -t PID -n ping google.com
```

**Solution**: Ensure network namespace is not enabled (it's disabled by default).

#### Issue: HTTPS errors

**Cause**: SSL/TLS certificate validation failing.

**Solution**:
```bash
# Check system certificates
ls /etc/ssl/certs/

# Update CA certificates
sudo update-ca-certificates
```

### Security Issues

#### Issue: "Sandbox support not available"

**Cause**: Running on a system without namespace support.

**Effect**: Browser runs with limited sandboxing (still safer than no sandboxing).

**Solution**: 
- Use a Linux kernel 4.6+ with namespace support
- Or accept limited sandboxing mode

#### Issue: Permission denied when reading files

**Expected behavior**: Tabs cannot read arbitrary files (by design).

**Workaround**: Use the browser's file upload dialog (not yet implemented).

### Development Issues

#### Issue: Changes not reflected

**Solution**: Rebuild both binaries
```bash
cargo clean
cargo build --release
```

#### Issue: Want to disable sandbox for debugging

**Not currently supported**: The --no-sandbox flag exists but isn't exposed in main process yet.

**Workaround**: Comment out sandbox application in `src/tab_process/main.rs`

## Getting Help

### Gather Information

When asking for help, provide:

1. **System information**
```bash
uname -a
cat /etc/os-release
```

2. **Rust version**
```bash
rustc --version
cargo --version
```

3. **GTK/WebKit versions**
```bash
pkg-config --modversion gtk4
pkg-config --modversion webkit2gtk-4.1
```

4. **Full error log**
```bash
RUST_LOG=debug cargo run 2>&1 | tee browser.log
```

5. **Kernel configuration**
```bash
cat /proc/sys/kernel/unprivileged_userns_clone
grep SECCOMP /boot/config-$(uname -r)
```

### Debug Mode

For development debugging, you can modify the code to be more verbose:

1. Edit `src/tab_process/main.rs` and set `no_sandbox: true`
2. Increase log level: `RUST_LOG=trace`
3. Add print statements in critical paths

### Known Limitations

1. **No built-in download manager**: Downloads not yet implemented
2. **No bookmark/history**: Basic browser only
3. **No extensions**: Not supported
4. **Single window**: No multi-window support
5. **No preferences UI**: Edit code to change settings

## Testing Checklist

Use this to verify everything is working:

- [ ] Browser starts without errors
- [ ] Can create new tabs (+ button)
- [ ] Can switch between tabs
- [ ] Can close tabs (× button)
- [ ] URL bar accepts input
- [ ] Can navigate to https://example.com
- [ ] Page loads and displays correctly
- [ ] Back/forward buttons work
- [ ] Reload button works
- [ ] Status bar shows current URL
- [ ] Multiple tabs can run simultaneously
- [ ] Closing tab doesn't crash browser
- [ ] Sandbox messages in log (if enabled)

## Platform-Specific Notes

### Ubuntu 22.04 LTS
- Fully supported
- All features work out of box after installing deps

### Fedora 39+
- Fully supported
- May need to enable user namespaces

### Arch Linux
- Fully supported
- Latest packages, best support

### Debian 12
- Fully supported
- Stable packages

### Older Distributions
- May need to enable user namespaces
- Seccomp might not work on very old kernels (< 4.14)
- Consider using newer LTS release

### Non-Linux
- **macOS**: Not supported (Linux-specific sandboxing)
- **Windows**: Not supported (Linux-specific sandboxing)
- **BSD**: Not supported (requires Linux namespaces)
