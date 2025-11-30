#!/bin/bash

# Quick start script for Secure Browser

set -e

echo "=== Secure Browser Quick Start ==="
echo ""

# Check if user namespaces are enabled
if [ -f /proc/sys/kernel/unprivileged_userns_clone ]; then
    USERNS=$(cat /proc/sys/kernel/unprivileged_userns_clone)
    if [ "$USERNS" = "0" ]; then
        echo "⚠️  User namespaces are disabled. Sandboxing will be limited."
        echo "    To enable: sudo sysctl -w kernel.unprivileged_userns_clone=1"
        echo ""
    else
        echo "✓ User namespaces enabled"
    fi
fi

# Build if needed (both binaries)
if [ ! -f "target/release/secure-browser" ] || [ ! -f "target/release/tab-process" ]; then
    echo "Building browser (both main and tab-process binaries)..."
    cargo build --release
    echo "✓ Build complete"
    echo "  - Main browser: target/release/secure-browser"
    echo "  - Tab process: target/release/tab-process"
    echo ""
fi

# Run with appropriate logging
echo "Starting Secure Browser..."
echo "- Main window will open automatically"
echo "- Tab processes spawn automatically when you create tabs"
echo "- Press Ctrl+C in this terminal to stop"
echo ""
echo "NOTE: Must use release build (tab-process must be in same directory as main binary)"
echo ""

RUST_LOG=${RUST_LOG:-info} exec ./target/release/secure-browser
