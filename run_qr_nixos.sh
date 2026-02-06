#!/usr/bin/env bash
# NixOS QR Generator - Full library support

echo "🚀 Starting QR Generator on NixOS GNOME..."

# NixOS system libraries
export LD_LIBRARY_PATH="/run/current-system/sw/lib:/run/opengl-driver/lib:$LD_LIBRARY_PATH"

# Add Wayland
for lib in /nix/store/*-wayland-1*/lib; do
  [ -d "$lib" ] && export LD_LIBRARY_PATH="$lib:$LD_LIBRARY_PATH"
done

# Add libxkbcommon
for lib in /nix/store/*-libxkbcommon-*/lib; do
  [ -d "$lib" ] && export LD_LIBRARY_PATH="$lib:$LD_LIBRARY_PATH"
done

# Add Mesa/GL
for lib in /nix/store/*-mesa-*/lib; do
  [ -d "$lib" ] && export LD_LIBRARY_PATH="$lib:$LD_LIBRARY_PATH"
done

# Add libglvnd
for lib in /nix/store/*-libglvnd-*/lib; do
  [ -d "$lib" ] && export LD_LIBRARY_PATH="$lib:$LD_LIBRARY_PATH"
done

echo "✓ Libraries configured"
echo ""

./target/release/qr
