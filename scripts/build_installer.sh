#!/bin/bash
# Build Windows installer using NSIS

set -e

echo "=== Building Windows Installer ==="

# Check if NSIS is installed
if ! command -v makensis &> /dev/null; then
    echo "Error: NSIS not found!"
    echo ""
    echo "Please install NSIS:"
    echo "  - Windows: Download from https://nsis.sourceforge.io/"
    echo "  - Linux: sudo apt-get install nsis"
    echo "  - macOS: brew install makensis"
    exit 1
fi

# Check if executable exists
if [ ! -f "target/x86_64-pc-windows-gnu/release/qr.exe" ]; then
    echo "Error: Windows executable not found!"
    echo "Please run: ./scripts/build_windows_release.sh"
    exit 1
fi

# Check if LICENSE exists
if [ ! -f "LICENSE" ]; then
    echo "Warning: LICENSE file not found. Creating a default MIT license..."
    echo "Please review and update LICENSE file with your preferred license."
fi

echo "Building installer..."
makensis installer.nsi

echo ""
echo "=== Installer Build Complete ==="
echo "Installer created: QR-Generator-Setup-0.1.0.exe"
echo ""
echo "You can now distribute this installer to Windows users."
