mod error;
mod settings;
mod export;
mod theme;
mod history;
mod decode;
mod batch;
mod config;

use eframe::{App, Frame, NativeOptions, egui};
use egui::{Color32, ColorImage, TextureHandle, TextureOptions};
use qrcode::{
    QrCode,
    render::svg,
    types::Color as QrColor,
};
use error::{AppError, Result};
use settings::{QrSettings, QrSize};
use export::{export_png, export_jpeg, export_svg, copy_to_clipboard};
use theme::Theme;
use history::History;
use decode::{decode_from_file, decode_from_color_image};

fn main() -> eframe::Result<()> {
    let mut options = NativeOptions::default();
    options.viewport.inner_size = Some(egui::vec2(700.0, 900.0));

    eframe::run_native(
        "SVG QR Kod Oluşturucu",
        options,
        Box::new(|_cc| Ok(Box::new(QrApp::default()))),
    )
}

struct QrApp {
    input: String,
    settings: QrSettings,
    preview_texture: Option<TextureHandle>,
    cached_image: Option<ColorImage>,
    cached_svg: Option<String>,
    last_input: String,
    last_settings: QrSettings,
    status: Option<String>,
    status_color: Color32,
    theme: Theme,
    zoom: f32,
    history: History,
    show_history: bool,
    show_decode_panel: bool,
}

impl Default for QrApp {
    fn default() -> Self {
        Self {
            input: "https://www.example.com".to_owned(),
            settings: QrSettings::default(),
            preview_texture: None,
            cached_image: None,
            cached_svg: None,
            last_input: String::new(),
            last_settings: QrSettings::default(),
            status: Some("Hoş geldiniz. Bir metin veya URL girerek QR kod oluşturabilirsiniz.".to_owned()),
            status_color: Color32::GRAY,
            theme: Theme::default(),
            zoom: 1.0,
            history: History::default(),
            show_history: false,
            show_decode_panel: false,
        }
    }
}

impl App for QrApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        self.theme.apply(ctx);

        let trimmed = self.input.trim();
        let needs_regen = !trimmed.is_empty() && 
            (self.last_input != trimmed || self.last_settings != self.settings);

        if needs_regen {
            match render_qr(trimmed, &self.settings) {
                Ok((image, svg)) => {
                    self.preview_texture =
                        Some(ctx.load_texture("qr_preview", image.clone(), TextureOptions::NEAREST));
                    self.cached_image = Some(image);
                    self.cached_svg = Some(svg);
                    self.last_input = trimmed.to_owned();
                    self.last_settings = self.settings;
                    self.status = Some("Ön izleme güncellendi.".to_owned());
                    self.status_color = Color32::GREEN;
                    self.history.add(trimmed.to_owned(), self.settings);
                }
                Err(err) => {
                    self.cached_svg = None;
                    self.cached_image = None;
                    self.preview_texture = None;
                    self.status = Some(format!("QR oluşturulamadı: {err}"));
                    self.status_color = Color32::RED;
                }
            }
        } else if trimmed.is_empty() && !self.last_input.is_empty() {
             self.preview_texture = None;
             self.cached_image = None;
             self.cached_svg = None;
             self.last_input = String::new();
             self.status = Some("Lütfen bir metin giriniz.".to_owned());
             self.status_color = Color32::YELLOW;
        }

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("SVG QR Kod Oluşturucu");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(self.theme.label()).clicked() {
                        self.theme.toggle();
                    }
                    if ui.button("🔍 QR Oku").clicked() {
                        self.show_decode_panel = !self.show_decode_panel;
                    }
                    if ui.button(format!("📜 Geçmiş ({})", self.history.len())).clicked() {
                        self.show_history = !self.show_history;
                    }
                });
            });
        });

        if self.show_history {
            egui::SidePanel::left("history_panel")
                .default_width(200.0)
                .show(ctx, |ui| {
                    ui.heading("Geçmiş");
                    ui.separator();
                    
                    if self.history.is_empty() {
                        ui.label("Henüz geçmiş yok");
                    } else {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for entry in self.history.entries() {
                                let text_preview = if entry.text.len() > 30 {
                                    format!("{}...", &entry.text[..30])
                                } else {
                                    entry.text.clone()
                                };
                                
                                if ui.button(&text_preview).clicked() {
                                    self.input = entry.text.clone();
                                    self.settings = entry.settings;
                                }
                                ui.add_space(5.0);
                            }
                        });
                        
                        ui.separator();
                        if ui.button("🗑️ Geçmişi Temizle").clicked() {
                            self.history.clear();
                        }
                    }
                });
        }

        if self.show_decode_panel {
            egui::SidePanel::right("decode_panel")
                .default_width(250.0)
                .show(ctx, |ui| {
                    ui.heading("🔍 QR Kod Oku");
                    ui.separator();
                    
                    ui.label("Mevcut QR'dan oku:");
                    if ui.add_enabled(
                        self.cached_image.is_some(),
                        egui::Button::new("📷 Önizlemeden Oku")
                    ).clicked() {
                        self.handle_decode_preview();
                    }
                    
                    ui.add_space(10.0);
                    
                    ui.label("Dosyadan QR oku:");
                    if ui.button("📂 Dosya Seç...").clicked() {
                        self.handle_decode_file();
                    }
                    
                    ui.add_space(10.0);
                    ui.separator();
                    ui.label("💡 İpucu:");
                    ui.label("PNG, JPEG veya SVG formatındaki QR kodları okuyabilirsiniz.");
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);

            ui.group(|ui| {
                ui.label("Metin veya URL:");
                ui.add(egui::TextEdit::singleline(&mut self.input)
                    .hint_text("Örn: https://example.com")
                    .desired_width(f32::INFINITY));
            });

            ui.add_space(10.0);

            ui.group(|ui| {
                ui.label("⚙️ Ayarlar");
                ui.separator();
                
                ui.horizontal(|ui| {
                    ui.label("Boyut:");
                    egui::ComboBox::from_id_salt("size_combo")
                        .selected_text(self.settings.size.label())
                        .show_ui(ui, |ui| {
                            for size in QrSize::all() {
                                ui.selectable_value(&mut self.settings.size, size, size.label());
                            }
                        });
                    
                    ui.add_space(10.0);
                    
                    ui.label("Hata Düzeltme:");
                    egui::ComboBox::from_id_salt("ec_combo")
                        .selected_text(QrSettings::ec_level_label(&self.settings.ec_level))
                        .show_ui(ui, |ui| {
                            for level in QrSettings::all_ec_levels() {
                                ui.selectable_value(
                                    &mut self.settings.ec_level, 
                                    level, 
                                    QrSettings::ec_level_label(&level)
                                );
                            }
                        });
                });

                ui.add_space(5.0);

                ui.horizontal(|ui| {
                    ui.label("Renkler:");
                    ui.color_edit_button_srgba(&mut self.settings.fg_color);
                    ui.label("Ön Plan");
                    ui.add_space(10.0);
                    ui.color_edit_button_srgba(&mut self.settings.bg_color);
                    ui.label("Arka Plan");
                });
                
                ui.add_space(5.0);
                
                ui.horizontal(|ui| {
                    ui.label("Önizleme Zoom:");
                    ui.add(egui::Slider::new(&mut self.zoom, 0.5..=2.0)
                        .text("x")
                        .step_by(0.1));
                });
            });

            ui.add_space(10.0);

            ui.vertical_centered(|ui| {
                 if let Some(texture) = &self.preview_texture {
                    let size = texture.size();
                    let display_size = egui::vec2(
                        size[0] as f32 * self.zoom,
                        size[1] as f32 * self.zoom
                    );
                    ui.add(egui::Image::new(texture).fit_to_exact_size(display_size));
                } else {
                    ui.label("QR Kod Ön İzleme");
                    let preview_size = (self.settings.size.to_pixels() as f32 * self.zoom).min(400.0);
                    let (rect, _response) = ui.allocate_exact_size(
                        egui::vec2(preview_size, preview_size), 
                        egui::Sense::hover()
                    );
                    ui.painter().rect_filled(rect, 4.0, Color32::from_gray(30));
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "❓",
                        egui::FontId::proportional(48.0),
                        Color32::GRAY,
                    );
                }
            });

            ui.add_space(15.0);

            ui.vertical_centered(|ui| {
                let enabled = self.cached_image.is_some();
                
                ui.horizontal(|ui| {
                    if ui.add_enabled(enabled, egui::Button::new("💾 SVG")).clicked() {
                        self.handle_save_svg();
                    }
                    if ui.add_enabled(enabled, egui::Button::new("🖼️ PNG")).clicked() {
                        self.handle_save_png();
                    }
                    if ui.add_enabled(enabled, egui::Button::new("📷 JPEG")).clicked() {
                        self.handle_save_jpeg();
                    }
                    if ui.add_enabled(enabled, egui::Button::new("📋 Panoya")).clicked() {
                        self.handle_copy_clipboard();
                    }
                });
            });

            if let Some(status) = &self.status {
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(5.0);
                ui.colored_label(self.status_color, status);
            }
        });
    }
}

impl QrApp {
    fn handle_save_svg(&mut self) {
        if let Some(svg) = &self.cached_svg {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("SVG Image", &["svg"])
                .set_file_name("qr-code.svg")
                .save_file() 
            {
                 match export_svg(svg, &path) {
                    Ok(_) => {
                        self.status = Some(format!("SVG başarıyla kaydedildi: {}", path.display()));
                        self.status_color = Color32::GREEN;
                    }
                    Err(err) => {
                         self.status = Some(format!("SVG kaydedilemedi: {err}"));
                         self.status_color = Color32::RED;
                    },
                }
            }
        }
    }

    fn handle_save_png(&mut self) {
        if let Some(image) = &self.cached_image {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("PNG Image", &["png"])
                .set_file_name("qr-code.png")
                .save_file()
            {
                 match export_png(image, &path) {
                    Ok(_) => {
                        self.status = Some(format!("PNG başarıyla kaydedildi: {}", path.display()));
                        self.status_color = Color32::GREEN;
                    }
                    Err(err) => {
                         self.status = Some(format!("PNG kaydedilemedi: {err}"));
                         self.status_color = Color32::RED;
                    },
                }
            }
        }
    }

    fn handle_save_jpeg(&mut self) {
        if let Some(image) = &self.cached_image {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("JPEG Image", &["jpg", "jpeg"])
                .set_file_name("qr-code.jpg")
                .save_file()
            {
                 match export_jpeg(image, &path, 95) {
                    Ok(_) => {
                        self.status = Some(format!("JPEG başarıyla kaydedildi: {}", path.display()));
                        self.status_color = Color32::GREEN;
                    }
                    Err(err) => {
                         self.status = Some(format!("JPEG kaydedilemedi: {err}"));
                         self.status_color = Color32::RED;
                    },
                }
            }
        }
    }

    fn handle_copy_clipboard(&mut self) {
        if let Some(image) = &self.cached_image {
            match copy_to_clipboard(image) {
                Ok(_) => {
                    self.status = Some("QR kod panoya kopyalandı! 📋".to_owned());
                    self.status_color = Color32::GREEN;
                }
                Err(err) => {
                    self.status = Some(format!("Panoya kopyalama başarısız: {err}"));
                    self.status_color = Color32::RED;
                }
            }
        }
    }

    fn handle_decode_preview(&mut self) {
        if let Some(image) = &self.cached_image {
            match decode_from_color_image(image) {
                Ok(text) => {
                    self.input = text.clone();
                    self.status = Some(format!("QR kod okundu: {}", text));
                    self.status_color = Color32::GREEN;
                }
                Err(err) => {
                    self.status = Some(format!("QR okunamadı: {err}"));
                    self.status_color = Color32::RED;
                }
            }
        }
    }

    fn handle_decode_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "bmp"])
            .pick_file()
        {
            match decode_from_file(&path) {
                Ok(text) => {
                    self.input = text.clone();
                    self.status = Some(format!("QR kod okundu: {}", text));
                    self.status_color = Color32::GREEN;
                }
                Err(err) => {
                    self.status = Some(format!("QR okunamadı: {err}"));
                    self.status_color = Color32::RED;
                }
            }
        }
    }
}

fn render_qr(text: &str, settings: &QrSettings) -> Result<(ColorImage, String)> {
    if text.is_empty() {
        return Err(AppError::InvalidInput("Metin boş olamaz.".to_owned()));
    }
    
    let code = QrCode::with_error_correction_level(text, settings.ec_level)?;
    let dimensions = settings.size.to_pixels();
    
    let fg_hex = format!("#{:02x}{:02x}{:02x}", 
        settings.fg_color.r(), settings.fg_color.g(), settings.fg_color.b());
    let bg_hex = format!("#{:02x}{:02x}{:02x}", 
        settings.bg_color.r(), settings.bg_color.g(), settings.bg_color.b());
    
    let svg = code
        .render::<svg::Color>()
        .min_dimensions(dimensions, dimensions)
        .max_dimensions(dimensions, dimensions)
        .dark_color(svg::Color(&fg_hex))
        .light_color(svg::Color(&bg_hex))
        .build();

    let scale = 6;
    let width = code.width() as usize;
    let size = width * scale;
    let mut pixels = Vec::with_capacity(size * size * 4);

    for y in 0..size {
        let module_y = y / scale;
        for x in 0..size {
            let module_x = x / scale;
            let module = code[(module_x, module_y)] != QrColor::Light;
            let color = if module {
                settings.fg_color
            } else {
                settings.bg_color
            };
            pixels.extend_from_slice(&color.to_array());
        }
    }

    let image = ColorImage::from_rgba_unmultiplied([size, size], &pixels);
    Ok((image, svg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_qr() {
        let settings = QrSettings::default();
        let result = render_qr("test", &settings);
        assert!(result.is_ok());
    }
}
