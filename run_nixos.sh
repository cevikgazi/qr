#!/usr/bin/env bash
# NixOS'ta QR uygulamasını çalıştırma script'i

echo "🚀 Starting QR Generator on NixOS..."

# Gerekli kütüphaneleri kontrol et
if [ -z "$DISPLAY" ] && [ -z "$WAYLAND_DISPLAY" ]; then
    echo "❌ No display found (headless environment)"
    echo "Please run on a desktop environment with X11 or Wayland"
    exit 1
fi

# NixOS için gerekli kütüphanelerle çalıştır
nix-shell -p \
  wayland \
  libxkbcommon \
  xorg.libX11 \
  xorg.libXcursor \
  xorg.libXi \
  xorg.libXrandr \
  libGL \
  vulkan-loader \
  --run "cargo run --release"
