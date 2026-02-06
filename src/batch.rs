/// Batch processing - Toplu QR kod oluşturma
use crate::error::{AppError, Result};
use crate::settings::QrSettings;
use std::path::{Path, PathBuf};
use std::fs;
use qrcode::QrCode;

/// CSV'den toplu QR kod oluşturma
/// CSV format: text,filename (başlıksız)
pub fn batch_generate_from_csv(
    csv_path: &Path,
    output_dir: &Path,
    settings: &QrSettings,
    format: ExportFormat,
) -> Result<Vec<PathBuf>> {
    // Create output directory
    fs::create_dir_all(output_dir)?;
    
    // Read CSV
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(csv_path)
        .map_err(|e| AppError::FileIO(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
    
    let mut generated = Vec::new();
    
    for (idx, result) in reader.records().enumerate() {
        let record = result
            .map_err(|e| AppError::FileIO(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        
        if record.len() < 1 {
            continue; // Skip empty lines
        }
        
        let text = &record[0];
        let filename = if record.len() >= 2 {
            record[1].to_string()
        } else {
            format!("qr_{:04}", idx + 1)
        };
        
        // Generate QR code
        let code = QrCode::with_error_correction_level(text, settings.ec_level)?;
        
        // Export based on format
        let output_path = match format {
            ExportFormat::Svg => {
                let path = output_dir.join(format!("{}.svg", filename));
                export_qr_svg(&code, &path, settings)?;
                path
            }
            ExportFormat::Png => {
                let path = output_dir.join(format!("{}.png", filename));
                export_qr_png(&code, &path, settings)?;
                path
            }
        };
        
        generated.push(output_path);
    }
    
    Ok(generated)
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub enum ExportFormat {
    Svg,
    Png,
}

fn export_qr_svg(code: &QrCode, path: &Path, settings: &QrSettings) -> Result<()> {
    let dimensions = settings.size.to_pixels();
    
    let fg_hex = format!("#{:02x}{:02x}{:02x}", 
        settings.fg_color.r(), settings.fg_color.g(), settings.fg_color.b());
    let bg_hex = format!("#{:02x}{:02x}{:02x}", 
        settings.bg_color.r(), settings.bg_color.g(), settings.bg_color.b());
    
    let svg = code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(dimensions, dimensions)
        .max_dimensions(dimensions, dimensions)
        .dark_color(qrcode::render::svg::Color(&fg_hex))
        .light_color(qrcode::render::svg::Color(&bg_hex))
        .build();
    
    fs::write(path, svg)?;
    Ok(())
}
#[allow(unused_variables)]

fn export_qr_png(code: &QrCode, path: &Path, settings: &QrSettings) -> Result<()> {
    use image::{ImageBuffer, Luma};
    use qrcode::types::Color as QrColor;
    
    let scale = 10;
    let width = code.width() as usize;
    let size = width * scale;
    
    let mut img: ImageBuffer<Luma<u8>, Vec<u8>> = ImageBuffer::new(size as u32, size as u32);
    
    for y in 0..size {
        let module_y = y / scale;
        for x in 0..size {
            let module_x = x / scale;
            let module = code[(module_x, module_y)] != QrColor::Light;
            let color = if module {
                Luma([0u8])
            } else {
                Luma([255u8])
            };
            img.put_pixel(x as u32, y as u32, color);
        }
    }
    
    img.save(path)
        .map_err(|e| AppError::FileIO(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
    
    Ok(())
}

/// Şablon işleme - {{variable}} değerlerini değiştir
pub fn process_template(template: &str, variables: &std::collections::HashMap<String, String>) -> String {
    let mut result = template.to_string();
    
    for (key, value) in variables {
        let placeholder = format!("{{{{{}}}}}", key);
        result = result.replace(&placeholder, value);
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_process_template() {
        let template = "Hello {{name}}, your ID is {{id}}";
        let mut vars = HashMap::new();
        vars.insert("name".to_string(), "World".to_string());
        vars.insert("id".to_string(), "12345".to_string());
        
        let result = process_template(template, &vars);
        assert_eq!(result, "Hello World, your ID is 12345");
    }

    #[test]
    fn test_process_template_url() {
        let template = "https://example.com/user/{{username}}";
        let mut vars = HashMap::new();
        vars.insert("username".to_string(), "alice".to_string());
        
        let result = process_template(template, &vars);
        assert_eq!(result, "https://example.com/user/alice");
    }

    #[test]
    fn test_batch_csv() {
        use std::io::Write;
        
        // Create temp CSV
        let temp_dir = std::env::temp_dir();
        let csv_path = temp_dir.join("test_batch.csv");
        let mut file = fs::File::create(&csv_path).unwrap();
        writeln!(file, "Test 1,file1").unwrap();
        writeln!(file, "Test 2,file2").unwrap();
        
        // Create output dir
        let output_dir = temp_dir.join("test_batch_output");
        
        let settings = QrSettings::default();
        let result = batch_generate_from_csv(&csv_path, &output_dir, &settings, ExportFormat::Svg);
        
        assert!(result.is_ok());
        let generated = result.unwrap();
        assert_eq!(generated.len(), 2);
        
        // Cleanup
        fs::remove_file(csv_path).ok();
        fs::remove_dir_all(output_dir).ok();
    }
}
