# 🎨 SVG QR Kod Oluşturucu

Modern, kullanıcı dostu ve özellik dolu bir masaüstü QR kod oluşturucu. Rust ve egui ile yazılmış, tam Türkçe arayüz ile QR kodlarınızı kolayca oluşturun, özelleştirin, okuyun ve dışa aktarın.

[![Tests](https://img.shields.io/badge/tests-23%2F23%20passing-brightgreen)](.)
[![Rust](https://img.shields.io/badge/rust-2021%20edition-orange)](.)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20NixOS-blue)](.)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

## ✨ Özellikler

### 🎨 Özelleştirme
- **Boyut Seçimi**: 128x128, 256x256, 512x512, 1024x1024 piksel
- **Hata Düzeltme**: Düşük (7%), Orta (15%), Yüksek (25%), Çok Yüksek (30%)
- **Renk Seçimi**: Tam RGB renk desteği (ön plan ve arka plan)
- **Zoom**: Önizleme için 0.5x - 2.0x yakınlaştırma

### 💾 Export Formatları
- **SVG**: Vektörel, sonsuz ölçeklenebilir
- **PNG**: Yüksek kalite raster format
- **JPEG**: Sıkıştırılmış, optimize edilmiş
- **Panoya Kopyala**: Hızlı paylaşım için

### 🔍 QR Kod Okuma
- **Dosyadan Okuma**: PNG, JPEG, BMP formatlarından QR decode
- **Önizlemeden Okuma**: Oluşturduğunuz QR'ı hemen test edin
- **Unicode Desteği**: Türkçe karakterler sorunsuz çalışır

### 📦 Toplu İşleme
- **CSV Import**: Toplu QR kod oluşturma
- **Şablon Sistemi**: `{{değişken}}` ile dinamik içerik
- **Batch Export**: Birden fazla QR'ı otomatik kaydet

### 🎯 Kullanıcı Deneyimi
- **Tema Desteği**: Aydınlık/Karanlık mod
- **Geçmiş**: Son 10 QR kodunuzu saklayın
- **Anlık Önizleme**: Değişiklikler anında görünür
- **Konfigürasyon**: Ayarlarınız otomatik kaydedilir
- **Türkçe Arayüz**: Tam Türkçe dil desteği

## 🚀 Kurulum

### Windows

[**İndir: qr.exe (v0.1.0)**](../../releases/latest)

Kurulum gerektirmez, doğrudan çalıştırın.

### Linux / NixOS

```bash
# Bağımlılıkları yükleyin (Ubuntu/Debian)
sudo apt-get install libwayland-dev libxkbcommon-dev libx11-dev

# Çalıştırın
cargo run --release
```

**NixOS için:**
```bash
./run_qr_nixos.sh
```

## 🛠️ Kaynak Koddan Derleme

### Gereksinimler
- Rust 1.70+ (2021 edition)
- Cargo

### Linux/NixOS

```bash
# Projeyi klonlayın
git clone https://github.com/cevikgazi/qr.git
cd qr

# Test edin
cargo test

# Çalıştırın
cargo run --release
```

### Windows için Cross-Compile (NixOS/Linux'tan)

```bash
# NixOS'ta Windows .exe oluşturun
./build_windows.sh

# Oluşan dosya:
# target/x86_64-pc-windows-gnu/release/qr.exe
```

## 📝 Kullanım

### Temel Kullanım

1. **Metin Girin**: URL veya herhangi bir metin
2. **Özelleştirin**: Boyut, renk, hata düzeltme seçin
3. **Önizleyin**: Zoom ile yakınlaştırın
4. **Dışa Aktarın**: SVG, PNG, JPEG veya panoya kopyalayın

### QR Kod Okuma

1. **Dosyadan**: 🔍 QR Oku → 📂 Dosya Seç
2. **Önizlemeden**: QR oluştur → 📷 Önizlemeden Oku

### Toplu QR Oluşturma

CSV dosyası oluşturun (`data.csv`):
```csv
https://example.com/user/1,user1
https://example.com/user/2,user2
Product Code: ABC123,product_abc
```

Batch processing API ile:
```rust
use qr::batch::{batch_generate_from_csv, ExportFormat};
use qr::settings::QrSettings;

let settings = QrSettings::default();
let output = batch_generate_from_csv(
    Path::new("data.csv"),
    Path::new("output/"),
    &settings,
    ExportFormat::Png
)?;
```

## 📦 Proje Yapısı

```
qr/
├── src/
│   ├── main.rs          # Ana uygulama & UI
│   ├── error.rs         # Hata yönetimi
│   ├── settings.rs      # QR ayarları
│   ├── export.rs        # Export fonksiyonları
│   ├── theme.rs         # Tema yönetimi
│   ├── history.rs       # Geçmiş yönetimi
│   ├── decode.rs        # QR okuma
│   ├── batch.rs         # Toplu işleme
│   └── config.rs        # Konfigürasyon
├── scripts/
│   ├── build_complete_release.sh
│   ├── build_windows_release.sh
│   └── build_installer.sh
├── run_qr_nixos.sh      # NixOS çalıştırma
├── build_windows.sh     # Windows build
├── shell.nix            # Nix development shell
├── flake.nix            # Nix flakes
└── README.md
```

## 🧪 Test

```bash
# Tüm testleri çalıştır
cargo test

# Detaylı output
cargo test -- --nocapture
```

**Test Coverage**: 23 test, %100 başarı

## 🐛 Sorun Giderme

### NixOS Wayland Hatası

```bash
# run_qr_nixos.sh kullanın (otomatik düzeltir)
./run_qr_nixos.sh
```

### Windows DLL Eksik

Uygulama statik olarak derlenmiştir, harici DLL gerektirmez.

## 🤝 Katkıda Bulunma

Katkılarınızı bekliyoruz!

1. Fork yapın
2. Feature branch oluşturun (`git checkout -b feature/amazing`)
3. Test ekleyin (`cargo test`)
4. Commit edin (`git commit -m 'Add amazing feature'`)
5. Push edin (`git push origin feature/amazing`)
6. Pull Request açın

## 📄 Lisans

MIT License - Detaylar için [LICENSE](LICENSE) dosyasına bakın.

## 🙏 Teşekkürler

Bu proje şu harika kütüphaneleri kullanıyor:

- [egui](https://github.com/emilk/egui) - GUI framework
- [qrcode](https://github.com/kennytm/qrcode-rust) - QR kod oluşturma
- [rqrr](https://github.com/WanzenBug/rqrr) - QR kod okuma
- [image](https://github.com/image-rs/image) - Görüntü işleme
- [arboard](https://github.com/1Password/arboard) - Clipboard
- [rfd](https://github.com/PolyMeilex/rfd) - Dosya dialog'ları
- [csv](https://github.com/BurntSushi/rust-csv) - CSV işleme
- [confy](https://github.com/rust-cli/confy) - Konfigürasyon
- [serde](https://github.com/serde-rs/serde) - Serialization

## 📊 İstatistikler

- **Toplam Satır**: 1405 satır Rust
- **Test Coverage**: 23 test (%100)
- **Modül**: 8 modül
- **Platform**: Windows, Linux, NixOS
- **Lisans**: MIT

## 🗺️ Yol Haritası

### Tamamlanan ✅
- [x] Temel QR oluşturma
- [x] Multi-format export
- [x] Tema desteği
- [x] QR kod okuma
- [x] Batch processing
- [x] Konfigürasyon yönetimi

### Gelecek Planları 🔮
- [ ] Logo ekleme desteği
- [ ] Özel şekiller
- [ ] Multi-dil desteği
- [ ] Command-line interface

---

**Geliştirici**: [@cevikgazi](https://github.com/cevikgazi)  
**Versiyon**: 0.1.0  
**Son Güncelleme**: Şubat 2024

⭐ Projeyi beğendiyseniz yıldız vermeyi unutmayın!
