/// Uygulama konfigürasyon yönetimi
use serde::{Deserialize, Serialize};
use crate::settings::{QrSettings, QrSize};
use crate::theme::Theme;
use qrcode::EcLevel;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Varsayılan QR ayarları
    pub default_settings: QrSettings,
    
    /// Tema tercihi
    pub theme: Theme,
    
    /// Geçmişi otomatik kaydet
    pub auto_save_history: bool,
    
    /// Maksimum geçmiş girişi
    pub max_history_entries: usize,
    
    /// Son kullanılan kayıt dizini
    pub last_save_dir: Option<PathBuf>,
    
    /// Varsayılan zoom
    pub default_zoom: f32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            default_settings: QrSettings::default(),
            theme: Theme::Light,
            auto_save_history: true,
            max_history_entries: 10,
            last_save_dir: None,
            default_zoom: 1.0,
        }
    }
}

impl AppConfig {
    /// Konfigürasyonu yükle
    pub fn load() -> Self {
        confy::load("qr-generator", "config")
            .unwrap_or_else(|_| Self::default())
    }
    
    /// Konfigürasyonu kaydet
    pub fn save(&self) -> Result<(), confy::ConfyError> {
        confy::store("qr-generator", "config", self)
    }
    
    /// Konfigürasyon dosya yolunu al
    #[allow(dead_code)]
    pub fn config_path() -> Option<PathBuf> {
        confy::get_configuration_file_path("qr-generator", "config").ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.default_settings.size, QrSize::Medium);
        assert_eq!(config.default_settings.ec_level, EcLevel::M);
        assert_eq!(config.theme, Theme::Light);
        assert_eq!(config.auto_save_history, true);
        assert_eq!(config.max_history_entries, 10);
        assert_eq!(config.default_zoom, 1.0);
    }

    #[test]
    fn test_config_load_save() {
        let mut config = AppConfig::default();
        config.theme = Theme::Dark;
        config.default_zoom = 1.5;
        
        // Save
        let result = config.save();
        assert!(result.is_ok());
        
        // Load
        let loaded = AppConfig::load();
        assert_eq!(loaded.theme, Theme::Dark);
        assert_eq!(loaded.default_zoom, 1.5);
    }
}
