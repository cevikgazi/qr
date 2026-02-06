# Build Scripts

Bu dizin Windows release ve dağıtım için gerekli scriptleri içerir.

## Kullanım

### Hızlı Build (Önerilen)

Tüm adımları otomatik çalıştırır:

```bash
./scripts/build_complete_release.sh
```

### Adım Adım Build

1. **Windows executable build:**
   ```bash
   ./scripts/build_windows_release.sh
   ```

2. **DLL kontrolü:**
   ```bash
   ./scripts/collect_dlls.sh
   ```

3. **Installer oluşturma (NSIS gerekli):**
   ```bash
   ./scripts/build_installer.sh
   ```

## Gereksinimler

- Rust toolchain (rustup)
- `x86_64-pc-windows-gnu` target
- NSIS (installer için, opsiyonel)
- zip (arşiv için, opsiyonel)

## Output

Build işlemi şunları üretir:

- `release-package/qr.exe` - Windows executable
- `QR-Generator-Setup-0.1.0.exe` - Windows installer (NSIS varsa)
- `QR-Generator-v0.1.0-Windows-x64.zip` - ZIP arşiv (zip varsa)

## Cross-Compilation

Linux/macOS'ta Windows için build yapıyorsanız:

```bash
# MinGW kurulumu (Ubuntu/Debian)
sudo apt-get install mingw-w64

# Target ekleme
rustup target add x86_64-pc-windows-gnu
```
