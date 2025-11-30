#!/bin/bash

# Simple start script that uses release build
# This avoids the cargo run debug/release confusion

set -e

cd "$(dirname "$0")"

# Build if needed
if [ ! -f "target/release/secure-browser" ] || [ ! -f "target/release/tab-process" ]; then
    echo "Building release binaries..."
    cargo build --release
    echo ""
fi

# Run the release binary directly
echo "Starting Secure Browser (release mode)..."
echo ""
RUST_LOG=${RUST_LOG:-info} exec ./target/release/secure-browser
