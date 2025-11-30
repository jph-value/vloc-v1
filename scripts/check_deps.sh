#!/bin/bash

# Dependency checker for Secure Browser

echo "=== Secure Browser Dependency Checker ==="
echo ""

EXIT_CODE=0

# Check for Rust
echo -n "Checking Rust... "
if command -v rustc &> /dev/null; then
    VERSION=$(rustc --version)
    echo "✓ $VERSION"
else
    echo "✗ Not found"
    echo "  Install from: https://rustup.rs/"
    EXIT_CODE=1
fi

# Check for Cargo
echo -n "Checking Cargo... "
if command -v cargo &> /dev/null; then
    VERSION=$(cargo --version)
    echo "✓ $VERSION"
else
    echo "✗ Not found"
    EXIT_CODE=1
fi

# Check for pkg-config
echo -n "Checking pkg-config... "
if command -v pkg-config &> /dev/null; then
    VERSION=$(pkg-config --version)
    echo "✓ version $VERSION"
else
    echo "✗ Not found"
    echo "  Install: sudo apt-get install pkg-config"
    EXIT_CODE=1
fi

# Check for GTK4
echo -n "Checking GTK4... "
if pkg-config --exists gtk4 2>/dev/null; then
    VERSION=$(pkg-config --modversion gtk4)
    echo "✓ version $VERSION"
else
    echo "✗ Not found"
    echo "  Install: sudo apt-get install libgtk-4-dev"
    EXIT_CODE=1
fi

# Check for WebKit2GTK
echo -n "Checking WebKit2GTK 4.1... "
if pkg-config --exists webkit2gtk-4.1 2>/dev/null; then
    VERSION=$(pkg-config --modversion webkit2gtk-4.1)
    echo "✓ version $VERSION"
elif pkg-config --exists webkit2gtk-4.0 2>/dev/null; then
    VERSION=$(pkg-config --modversion webkit2gtk-4.0)
    echo "⚠ Found 4.0 (version $VERSION), but 4.1 is preferred"
    echo "  Install: sudo apt-get install libwebkit2gtk-4.1-dev"
else
    echo "✗ Not found"
    echo "  Install: sudo apt-get install libwebkit2gtk-4.1-dev"
    EXIT_CODE=1
fi

# Check for GLib
echo -n "Checking GLib... "
if pkg-config --exists glib-2.0 2>/dev/null; then
    VERSION=$(pkg-config --modversion glib-2.0)
    echo "✓ version $VERSION"
else
    echo "✗ Not found"
    EXIT_CODE=1
fi

echo ""
echo "=== System Configuration ==="
echo ""

# Check user namespace support
echo -n "User namespaces... "
if [ -f /proc/sys/kernel/unprivileged_userns_clone ]; then
    VALUE=$(cat /proc/sys/kernel/unprivileged_userns_clone)
    if [ "$VALUE" = "1" ]; then
        echo "✓ Enabled"
    else
        echo "⚠ Disabled (sandbox will be limited)"
        echo "  Enable: sudo sysctl -w kernel.unprivileged_userns_clone=1"
    fi
else
    # Some systems don't have this file (means it's always enabled)
    echo "✓ Enabled (no restriction)"
fi

# Check seccomp support
echo -n "Seccomp support... "
if grep -q SECCOMP /boot/config-$(uname -r) 2>/dev/null; then
    echo "✓ Available"
elif [ -d /proc/sys/kernel/seccomp ]; then
    echo "✓ Available"
else
    echo "⚠ Unknown (may not be supported)"
fi

# Check /tmp writability
echo -n "/tmp directory... "
if [ -w /tmp ]; then
    echo "✓ Writable"
else
    echo "✗ Not writable (required for IPC sockets)"
    EXIT_CODE=1
fi

# Check display
echo -n "Display server... "
if [ -n "$DISPLAY" ]; then
    echo "✓ DISPLAY=$DISPLAY"
elif [ -n "$WAYLAND_DISPLAY" ]; then
    echo "✓ WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
else
    echo "⚠ No display variable set"
    echo "  You may need to set DISPLAY=:0"
fi

echo ""
echo "=== Summary ==="
echo ""

if [ $EXIT_CODE -eq 0 ]; then
    echo "✓ All dependencies satisfied!"
    echo ""
    echo "You can now build the browser:"
    echo "  cargo build --release"
    echo ""
    echo "Or run directly:"
    echo "  cargo run"
else
    echo "✗ Some dependencies are missing."
    echo ""
    echo "Quick install (Ubuntu/Debian):"
    echo "  sudo apt-get install build-essential pkg-config libgtk-4-dev libwebkit2gtk-4.1-dev"
    echo ""
    echo "See BUILD.md for detailed instructions."
fi

exit $EXIT_CODE
