#!/bin/bash
# Windows Release Build Script

set -e

echo "=== Building Windows Release ==="

# Check if target is installed
if ! rustup target list | grep -q "x86_64-pc-windows-gnu (installed)"; then
    echo "Installing x86_64-pc-windows-gnu target..."
    rustup target add x86_64-pc-windows-gnu
fi

# Build for Windows
echo "Building for Windows..."
cargo build --release --target x86_64-pc-windows-gnu

# Create release directory
RELEASE_DIR="release-package"
mkdir -p "$RELEASE_DIR"

# Copy executable
echo "Copying executable..."
cp target/x86_64-pc-windows-gnu/release/qr.exe "$RELEASE_DIR/"

# Copy assets if they exist
if [ -d "assets" ]; then
    echo "Copying assets..."
    cp -r assets "$RELEASE_DIR/"
fi

# Copy README
if [ -f "README.md" ]; then
    echo "Copying README..."
    cp README.md "$RELEASE_DIR/"
fi

echo ""
echo "=== Build Complete ==="
echo "Release package created in: $RELEASE_DIR/"
echo "Executable: $RELEASE_DIR/qr.exe"
echo ""
echo "Note: You may need to include MinGW DLLs for distribution."
echo "Run scripts/collect_dlls.sh to collect dependencies."
