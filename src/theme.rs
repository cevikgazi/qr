/// Tema yönetimi
use egui::{Context, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn label(&self) -> &'static str {
        match self {
            Theme::Light => "Aydınlık 🌞",
            Theme::Dark => "Karanlık 🌙",
        }
    }

    pub fn apply(&self, ctx: &Context) {
        let visuals = match self {
            Theme::Light => Visuals::light(),
            Theme::Dark => Visuals::dark(),
        };
        ctx.set_visuals(visuals);
    }

    pub fn toggle(&mut self) {
        *self = match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        };
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Light
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_toggle() {
        let mut theme = Theme::Light;
        assert_eq!(theme, Theme::Light);
        
        theme.toggle();
        assert_eq!(theme, Theme::Dark);
        
        theme.toggle();
        assert_eq!(theme, Theme::Light);
    }

    #[test]
    fn test_theme_label() {
        assert!(Theme::Light.label().contains("Aydınlık"));
        assert!(Theme::Dark.label().contains("Karanlık"));
    }
}
