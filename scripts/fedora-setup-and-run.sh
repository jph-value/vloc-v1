#!/bin/bash

# Automated Fedora setup and run script for Secure Browser
# This script will:
# 1. Install all dependencies
# 2. Enable user namespaces
# 3. Build the browser
# 4. Run it

set -e

echo "=========================================="
echo "  Secure Browser - Fedora Auto Setup"
echo "=========================================="
echo ""

# Check if running on Fedora
if [ ! -f /etc/fedora-release ]; then
    echo "⚠️  Warning: This doesn't appear to be Fedora"
    echo "Detected: $(cat /etc/os-release | grep PRETTY_NAME | cut -d'"' -f2)"
    echo "Continuing anyway..."
    echo ""
fi

# Function to check if a command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to check if a package is installed
package_installed() {
    rpm -q "$1" >/dev/null 2>&1
}

echo "Step 1: Installing system dependencies..."
echo "-------------------------------------------"

PACKAGES=(
    "gcc"
    "gcc-c++"
    "make"
    "pkg-config"
    "gtk4-devel"
    "webkit2gtk4.1-devel"
)

MISSING_PACKAGES=()

for pkg in "${PACKAGES[@]}"; do
    if ! package_installed "$pkg"; then
        MISSING_PACKAGES+=("$pkg")
    fi
done

if [ ${#MISSING_PACKAGES[@]} -gt 0 ]; then
    echo "Installing missing packages: ${MISSING_PACKAGES[*]}"
    sudo dnf install -y "${MISSING_PACKAGES[@]}"
    echo "✓ Packages installed"
else
    echo "✓ All packages already installed"
fi

echo ""

echo "Step 2: Checking Rust toolchain..."
echo "-------------------------------------------"

if ! command_exists rustc; then
    echo "Rust not found. Installing..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    echo "✓ Rust installed"
else
    echo "✓ Rust already installed: $(rustc --version)"
fi

echo ""

echo "Step 3: Enabling user namespaces..."
echo "-------------------------------------------"

if [ -f /proc/sys/kernel/unprivileged_userns_clone ]; then
    CURRENT_VALUE=$(cat /proc/sys/kernel/unprivileged_userns_clone)
    if [ "$CURRENT_VALUE" = "0" ]; then
        echo "Enabling user namespaces (requires sudo)..."
        sudo sysctl -w kernel.unprivileged_userns_clone=1
        echo "Making it permanent..."
        echo "kernel.unprivileged_userns_clone=1" | sudo tee -a /etc/sysctl.conf >/dev/null
        echo "✓ User namespaces enabled"
    else
        echo "✓ User namespaces already enabled"
    fi
else
    echo "✓ User namespaces enabled by default (no restriction)"
fi

echo ""

echo "Step 4: Building browser..."
echo "-------------------------------------------"

if [ ! -f "Cargo.toml" ]; then
    echo "❌ Error: Cargo.toml not found"
    echo "Make sure you're in the project directory: /home/fed/pvloct2"
    exit 1
fi

echo "Building release version (this may take a few minutes)..."
cargo build --release

if [ $? -eq 0 ]; then
    echo "✓ Build successful!"
else
    echo "❌ Build failed"
    exit 1
fi

echo ""

echo "Step 5: Launching browser..."
echo "-------------------------------------------"
echo ""
echo "Browser starting..."
echo "Press Ctrl+C in this terminal to stop the browser"
echo ""

# Run with info-level logging
RUST_LOG=info exec ./target/release/secure-browser
