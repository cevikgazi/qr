#!/bin/bash
# Complete Windows release build pipeline

set -e

echo "======================================"
echo "  Windows Release Build Pipeline"
echo "======================================"
echo ""

# Step 1: Run tests
echo "Step 1/5: Running tests..."
cargo test
echo "✓ Tests passed"
echo ""

# Step 2: Build Windows executable
echo "Step 2/5: Building Windows executable..."
./scripts/build_windows_release.sh
echo "✓ Windows build complete"
echo ""

# Step 3: Collect DLLs (info only, static linking used)
echo "Step 3/5: Checking dependencies..."
./scripts/collect_dlls.sh
echo "✓ Dependencies checked"
echo ""

# Step 4: Build installer (if NSIS available)
echo "Step 4/5: Building installer..."
if command -v makensis &> /dev/null; then
    ./scripts/build_installer.sh
    echo "✓ Installer created"
else
    echo "⚠ NSIS not found - skipping installer creation"
    echo "  Install NSIS to create installer: https://nsis.sourceforge.io/"
fi
echo ""

# Step 5: Create ZIP archive
echo "Step 5/5: Creating ZIP archive..."
ZIP_NAME="QR-Generator-v0.1.0-Windows-x64.zip"
if command -v zip &> /dev/null; then
    cd release-package
    zip -r "../${ZIP_NAME}" .
    cd ..
    echo "✓ ZIP archive created: ${ZIP_NAME}"
else
    echo "⚠ zip command not found - skipping ZIP creation"
fi
echo ""

echo "======================================"
echo "  Build Complete!"
echo "======================================"
echo ""
echo "Release artifacts:"
echo "  - Executable: release-package/qr.exe"
if [ -f "QR-Generator-Setup-0.1.0.exe" ]; then
    echo "  - Installer:  QR-Generator-Setup-0.1.0.exe"
fi
if [ -f "${ZIP_NAME}" ]; then
    echo "  - ZIP:        ${ZIP_NAME}"
fi
echo ""
echo "Ready for distribution!"
