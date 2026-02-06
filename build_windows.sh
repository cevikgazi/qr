#!/usr/bin/env bash
set -e

echo "🔨 Building Windows .exe with MinGW..."

# NixOS MinGW build
nix-shell -p pkgsCross.mingwW64.buildPackages.gcc pkgsCross.mingwW64.windows.pthreads --run '
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
  cargo build --release --target x86_64-pc-windows-gnu 2>&1 | grep -v "^warning:" | tail -20
'

if [ -f "target/x86_64-pc-windows-gnu/release/qr.exe" ]; then
  echo ""
  echo "✅ SUCCESS! Windows executable created!"
  echo "📦 File: target/x86_64-pc-windows-gnu/release/qr.exe"
  ls -lh target/x86_64-pc-windows-gnu/release/qr.exe
  echo ""
  echo "🎯 Transfer this .exe to Windows and run it!"
else
  echo "❌ Build failed"
  exit 1
fi
