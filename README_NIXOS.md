# NixOS Kurulum ve Çalıştırma Rehberi

## 🦀 NixOS'ta Çalıştırma

### Yöntem 1: Nix Shell (Hızlı)

```bash
# Gerekli kütüphanelerle çalıştır
nix-shell shell.nix --run "cargo run --release"

# Veya script kullan
./run_nixos.sh
```

### Yöntem 2: Nix Flakes (Modern)

```bash
# Flakes etkinleştir (NixOS configuration.nix)
nix.settings.experimental-features = [ "nix-command" "flakes" ];

# Build
nix build

# Çalıştır
./result/bin/qr-generator
```

### Yöntem 3: Direkt Cargo (Kütüphaneler kurulu ise)

```bash
cargo run --release
```

## 🔧 Sorun Giderme

### Wayland Hatası

```bash
# Wayland kütüphaneleri kur
nix-env -iA nixpkgs.wayland nixpkgs.libxkbcommon

# Veya shell.nix kullan
nix-shell
cargo run --release
```

### X11 Zorlama

```bash
# Wayland yerine X11 kullan
env -u WAYLAND_DISPLAY DISPLAY=:0 cargo run --release
```

### Library Path Hatası

```bash
# LD_LIBRARY_PATH ayarla
export LD_LIBRARY_PATH=$LD_LIBRARY_PATH:/run/opengl-driver/lib
cargo run --release
```

## 📦 NixOS Paketi Oluşturma

### System-wide kurulum:

```nix
# /etc/nixos/configuration.nix
environment.systemPackages = with pkgs; [
  (import /path/to/qr/flake.nix).packages.${system}.default
];
```

### Home Manager ile:

```nix
# home.nix
home.packages = [
  (import /path/to/qr/flake.nix).packages.${system}.default
];
```

## 🎯 Gereksinimler

NixOS'ta çalıştırmak için:

- **Masaüstü Ortamı**: GNOME, KDE, XFCE, etc.
- **Display Server**: Wayland veya X11
- **Rust**: 1.70+ (nix-shell ile otomatik)

## 📝 Notlar

- Headless ortamda GUI çalışmaz
- SSH üzerinden X11 forwarding ile çalıştırılabilir
- Tüm bağımlılıklar shell.nix'te tanımlı
