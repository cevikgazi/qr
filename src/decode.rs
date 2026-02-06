/// QR kod okuma/decode modülü
use crate::error::{AppError, Result};
use std::path::Path;
use image::{DynamicImage, GrayImage};

/// Dosyadan QR kod okuma
pub fn decode_from_file(path: &Path) -> Result<String> {
    let img = image::open(path)
        .map_err(|e| AppError::FileIO(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
    
    decode_from_image(&img)
}

/// DynamicImage'den QR kod okuma
pub fn decode_from_image(img: &DynamicImage) -> Result<String> {
    let img_gray = img.to_luma8();
    let mut img_prepared = rqrr::PreparedImage::prepare(img_gray);
    let grids = img_prepared.detect_grids();
    
    if grids.is_empty() {
        return Err(AppError::InvalidInput("QR kod bulunamadı".to_string()));
    }
    
    let (_meta, content) = grids[0].decode()
        .map_err(|_| AppError::InvalidInput("QR kod okunamadı".to_string()))?;
    
    Ok(content)
}

/// ColorImage'den QR kod okuma (egui uyumluluğu için)
pub fn decode_from_color_image(color_img: &egui::ColorImage) -> Result<String> {
    let [width, height] = color_img.size;
    let mut gray_img = GrayImage::new(width as u32, height as u32);
    
    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            let pixel = &color_img.pixels[idx];
            let r = pixel.r() as u32;
            let g = pixel.g() as u32;
            let b = pixel.b() as u32;
            let gray = ((r + g + b) / 3) as u8;
            gray_img.put_pixel(x as u32, y as u32, image::Luma([gray]));
        }
    }
    
    let mut img_prepared = rqrr::PreparedImage::prepare(gray_img);
    let grids = img_prepared.detect_grids();
    
    if grids.is_empty() {
        return Err(AppError::InvalidInput("QR kod bulunamadı".to_string()));
    }
    
    let (_meta, content) = grids[0].decode()
        .map_err(|_| AppError::InvalidInput("QR kod okunamadı".to_string()))?;
    
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrcode::QrCode;
    use image::{ImageBuffer, Luma};

    fn create_test_qr_image(text: &str) -> DynamicImage {
        let code = QrCode::new(text).unwrap();
        let size = code.width();
        let scale = 10;  // Larger scale for better detection
        let img_size = size * scale;
        
        let mut img: ImageBuffer<Luma<u8>, Vec<u8>> = ImageBuffer::new(img_size as u32, img_size as u32);
        
        for y in 0..img_size {
            for x in 0..img_size {
                let module = code[(x / scale, y / scale)];
                let color = if module == qrcode::types::Color::Dark {
                    Luma([0u8])
                } else {
                    Luma([255u8])
                };
                img.put_pixel(x as u32, y as u32, color);
            }
        }
        
        DynamicImage::ImageLuma8(img)
    }

    #[test]
    fn test_decode_simple() {
        let test_text = "Hello World";
        let img = create_test_qr_image(test_text);
        let result = decode_from_image(&img);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), test_text);
    }

    #[test]
    fn test_decode_url() {
        let test_url = "https://example.com";
        let img = create_test_qr_image(test_url);
        let result = decode_from_image(&img);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), test_url);
    }

    #[test]
    fn test_decode_unicode() {
        let test_text = "Türkçe test";
        let img = create_test_qr_image(test_text);
        let result = decode_from_image(&img);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), test_text);
    }

    #[test]
    fn test_decode_no_qr() {
        let img = DynamicImage::new_luma8(100, 100);
        let result = decode_from_image(&img);
        assert!(result.is_err());
    }
}
