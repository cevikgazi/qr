# NixOS development shell with all GUI dependencies
{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    # Rust toolchain
    rustc
    cargo
    rustfmt
    clippy
    
    # GUI dependencies
    wayland
    libxkbcommon
    xorg.libX11
    xorg.libXcursor
    xorg.libXi
    xorg.libXrandr
    xorg.libXinerama
    libGL
    vulkan-loader
    
    # Build tools
    pkg-config
    gcc
  ];
  
  # Environment variables for GUI
  shellHook = ''
    export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:${pkgs.lib.makeLibraryPath [
      pkgs.wayland
      pkgs.libxkbcommon
      pkgs.xorg.libX11
      pkgs.xorg.libXcursor
      pkgs.xorg.libXi
      pkgs.xorg.libXrandr
      pkgs.libGL
      pkgs.vulkan-loader
    ]}"
    
    echo "🦀 NixOS QR Generator Dev Shell"
    echo "Run: cargo run --release"
  '';
}
