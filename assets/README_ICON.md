# Icon için Not

Bu dizinde `icon.ico` dosyası bulunmalıdır.

## Icon Oluşturma

Bir QR kod ikonu oluşturmak için:

1. **Online araçlar:**
   - https://www.icoconverter.com/
   - https://convertio.co/png-ico/

2. **Önerilen boyutlar:**
   - 256x256
   - 128x128
   - 64x64
   - 48x48
   - 32x32
   - 16x16

3. **Basit QR icon konsepti:**
   - Siyah kare içinde beyaz QR pattern
   - Minimalist tasarım
   - Yüksek kontrast

## Geçici Çözüm

Icon olmadan da build yapabilirsiniz. Build script icon yoksa uyarı verir ama devam eder.

## Icon Kullanımı

Icon dosyasını `assets/icon.ico` olarak kaydedin ve rebuild yapın:

```bash
cargo build --release --target x86_64-pc-windows-gnu
```
