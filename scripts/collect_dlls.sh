#!/bin/bash
# Collect Windows DLLs for distribution

set -e

RELEASE_DIR="release-package"
EXE_PATH="target/x86_64-pc-windows-gnu/release/qr.exe"

if [ ! -f "$EXE_PATH" ]; then
    echo "Error: Executable not found at $EXE_PATH"
    echo "Please run build_windows_release.sh first"
    exit 1
fi

echo "=== Collecting DLLs ==="

# Check if ldd equivalent exists for Windows binary
if command -v x86_64-w64-mingw32-objdump &> /dev/null; then
    echo "Using objdump to find dependencies..."
    x86_64-w64-mingw32-objdump -p "$EXE_PATH" | grep "DLL Name:" || echo "No external DLL dependencies found"
elif command -v ldd &> /dev/null; then
    echo "Attempting to use ldd..."
    ldd "$EXE_PATH" 2>&1 | grep mingw || echo "No MinGW DLL dependencies found via ldd"
else
    echo "Warning: Cannot detect DLL dependencies automatically"
    echo "Common required DLLs for MinGW applications:"
    echo "  - libgcc_s_seh-1.dll"
    echo "  - libwinpthread-1.dll"
    echo "  - libstdc++-6.dll"
fi

echo ""
echo "=== DLL Collection Complete ==="
echo ""
echo "If your application requires MinGW runtime DLLs, you can:"
echo "1. Copy them from your MinGW installation"
echo "2. Static link by adding to .cargo/config.toml:"
echo "   [target.x86_64-pc-windows-gnu]"
echo "   rustflags = [\"-C\", \"link-arg=-static\"]"
