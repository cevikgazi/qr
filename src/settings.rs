/// QR Kod ayarları ve özelleştirme seçenekleri
use qrcode::EcLevel;
use egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum QrSize {
    Small,   // 128x128
    Medium,  // 256x256
    Large,   // 512x512
    XLarge,  // 1024x1024
}

impl QrSize {
    pub fn to_pixels(&self) -> u32 {
        match self {
            QrSize::Small => 128,
            QrSize::Medium => 256,
            QrSize::Large => 512,
            QrSize::XLarge => 1024,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            QrSize::Small => "Küçük (128x128)",
            QrSize::Medium => "Orta (256x256)",
            QrSize::Large => "Büyük (512x512)",
            QrSize::XLarge => "Çok Büyük (1024x1024)",
        }
    }

    pub fn all() -> [QrSize; 4] {
        [QrSize::Small, QrSize::Medium, QrSize::Large, QrSize::XLarge]
    }
}

impl Default for QrSize {
    fn default() -> Self {
        QrSize::Medium
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QrSettings {
    pub size: QrSize,
    pub ec_level: EcLevel,
    pub fg_color: Color32,
    pub bg_color: Color32,
}

// Manual Serialize/Deserialize for QrSettings due to EcLevel and Color32
impl Serialize for QrSettings {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("QrSettings", 4)?;
        state.serialize_field("size", &self.size)?;
        state.serialize_field("ec_level", &ec_level_to_str(&self.ec_level))?;
        state.serialize_field("fg_color", &color_to_array(&self.fg_color))?;
        state.serialize_field("bg_color", &color_to_array(&self.bg_color))?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for QrSettings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct QrSettingsHelper {
            size: QrSize,
            ec_level: String,
            fg_color: [u8; 4],
            bg_color: [u8; 4],
        }
        
        let helper = QrSettingsHelper::deserialize(deserializer)?;
        Ok(QrSettings {
            size: helper.size,
            ec_level: str_to_ec_level(&helper.ec_level),
            fg_color: Color32::from_rgba_unmultiplied(
                helper.fg_color[0],
                helper.fg_color[1],
                helper.fg_color[2],
                helper.fg_color[3],
            ),
            bg_color: Color32::from_rgba_unmultiplied(
                helper.bg_color[0],
                helper.bg_color[1],
                helper.bg_color[2],
                helper.bg_color[3],
            ),
        })
    }
}

fn ec_level_to_str(level: &EcLevel) -> &'static str {
    match level {
        EcLevel::L => "L",
        EcLevel::M => "M",
        EcLevel::Q => "Q",
        EcLevel::H => "H",
    }
}

fn str_to_ec_level(s: &str) -> EcLevel {
    match s {
        "L" => EcLevel::L,
        "M" => EcLevel::M,
        "Q" => EcLevel::Q,
        "H" => EcLevel::H,
        _ => EcLevel::M,
    }
}

fn color_to_array(color: &Color32) -> [u8; 4] {
    color.to_array()
}

impl Default for QrSettings {
    fn default() -> Self {
        Self {
            size: QrSize::default(),
            ec_level: EcLevel::M,
            fg_color: Color32::BLACK,
            bg_color: Color32::WHITE,
        }
    }
}

impl QrSettings {
    pub fn ec_level_label(level: &EcLevel) -> &'static str {
        match level {
            EcLevel::L => "Düşük (7%)",
            EcLevel::M => "Orta (15%)",
            EcLevel::Q => "Yüksek (25%)",
            EcLevel::H => "Çok Yüksek (30%)",
        }
    }

    pub fn all_ec_levels() -> [EcLevel; 4] {
        [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qr_size_pixels() {
        assert_eq!(QrSize::Small.to_pixels(), 128);
        assert_eq!(QrSize::Medium.to_pixels(), 256);
        assert_eq!(QrSize::Large.to_pixels(), 512);
        assert_eq!(QrSize::XLarge.to_pixels(), 1024);
    }

    #[test]
    fn test_default_settings() {
        let settings = QrSettings::default();
        assert_eq!(settings.size, QrSize::Medium);
        assert_eq!(settings.ec_level, EcLevel::M);
        assert_eq!(settings.fg_color, Color32::BLACK);
        assert_eq!(settings.bg_color, Color32::WHITE);
    }
    
    #[test]
    fn test_settings_serialization() {
        let settings = QrSettings::default();
        let json = serde_json::to_string(&settings).unwrap();
        let deserialized: QrSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(settings.size, deserialized.size);
        assert_eq!(settings.ec_level, deserialized.ec_level);
    }
}
