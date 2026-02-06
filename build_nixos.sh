#!/usr/bin/env bash
set -e

echo "🦀 Building for NixOS with proper Wayland linking..."

# NixOS için clean build
nix-shell -p \
  wayland \
  libxkbcommon \
  xorg.libX11 \
  xorg.libXcursor \
  xorg.libXi \
  xorg.libXrandr \
  libGL \
  vulkan-loader \
  pkg-config \
  --run '
  export PKG_CONFIG_PATH="$PKG_CONFIG_PATH:$(pkg-config --variable pc_path pkg-config)"
  cargo clean
  cargo build --release
'

echo ""
echo "✅ Build complete! Now run with libraries:"
echo "   nix-shell -p wayland libxkbcommon --run ./target/release/qr"
