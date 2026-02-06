/// Export fonksiyonları - PNG, JPEG, SVG ve clipboard
use crate::error::{AppError, Result};
use std::path::Path;
use image::RgbaImage;
use egui::ColorImage;

/// ColorImage'i RgbaImage'e dönüştür
pub fn color_image_to_rgba(color_img: &ColorImage) -> RgbaImage {
    let [width, height] = color_img.size;
    let mut rgba_data = Vec::with_capacity(width * height * 4);
    
    // ColorImage uses Color32, convert each pixel to u8 RGBA
    for pixel in &color_img.pixels {
        rgba_data.extend_from_slice(&pixel.to_array());
    }
    
    RgbaImage::from_raw(width as u32, height as u32, rgba_data)
        .expect("Failed to create RgbaImage from ColorImage")
}

/// PNG dosyası olarak kaydet
pub fn export_png(color_img: &ColorImage, path: &Path) -> Result<()> {
    let img = color_image_to_rgba(color_img);
    img.save(path)
        .map_err(|e| AppError::FileIO(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
    Ok(())
}

/// JPEG dosyası olarak kaydet
pub fn export_jpeg(color_img: &ColorImage, path: &Path, quality: u8) -> Result<()> {
    let img = color_image_to_rgba(color_img);
    
    // JPEG doesn't support transparency, convert to RGB
    let rgb_img: image::RgbImage = image::DynamicImage::ImageRgba8(img).to_rgb8();
    
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
        std::fs::File::create(path)?,
        quality
    );
    
    encoder.encode(
        rgb_img.as_raw(),
        rgb_img.width(),
        rgb_img.height(),
        image::ExtendedColorType::Rgb8
    ).map_err(|e| AppError::FileIO(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
    
    Ok(())
}

/// SVG dosyası olarak kaydet
pub fn export_svg(svg_content: &str, path: &Path) -> Result<()> {
    std::fs::write(path, svg_content)?;
    Ok(())
}

/// Panoya kopyala
pub fn copy_to_clipboard(color_img: &ColorImage) -> Result<()> {
    let img = color_image_to_rgba(color_img);
    let [width, height] = color_img.size;
    
    let img_data = arboard::ImageData {
        width: width,
        height: height,
        bytes: img.into_raw().into(),
    };
    
    let mut clipboard = arboard::Clipboard::new()
        .map_err(|e| AppError::FileIO(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
    
    clipboard.set_image(img_data)
        .map_err(|e| AppError::FileIO(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;

    fn create_test_image() -> ColorImage {
        let size = 10;
        let mut pixels = Vec::with_capacity(size * size * 4);
        for _ in 0..size * size {
            pixels.extend_from_slice(&Color32::BLACK.to_array());
        }
        ColorImage::from_rgba_unmultiplied([size, size], &pixels)
    }

    #[test]
    fn test_color_image_to_rgba() {
        let color_img = create_test_image();
        let rgba_img = color_image_to_rgba(&color_img);
        assert_eq!(rgba_img.width(), 10);
        assert_eq!(rgba_img.height(), 10);
    }

    #[test]
    fn test_export_png() {
        let color_img = create_test_image();
        let path = Path::new("/tmp/test_qr_export.png");
        let result = export_png(&color_img, path);
        assert!(result.is_ok());
        if path.exists() {
            std::fs::remove_file(path).ok();
        }
    }

    #[test]
    fn test_export_jpeg() {
        let color_img = create_test_image();
        let path = Path::new("/tmp/test_qr_export.jpg");
        let result = export_jpeg(&color_img, path, 90);
        assert!(result.is_ok());
        if path.exists() {
            std::fs::remove_file(path).ok();
        }
    }

    #[test]
    fn test_export_svg() {
        let svg_content = "<svg></svg>";
        let path = Path::new("/tmp/test_qr_export.svg");
        let result = export_svg(svg_content, path);
        assert!(result.is_ok());
        if path.exists() {
            std::fs::remove_file(path).ok();
        }
    }
}
