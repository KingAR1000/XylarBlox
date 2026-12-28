use crate::components::scenery::Scenery;
use crate::state::AppFont;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxTheme")]
pub enum Theme {
    #[default]
    #[serde(rename = "monochrome", alias = "adwaita", alias = "grid")]
    Monochrome,
    #[serde(rename = "mac_tahoe")]
    MacTahoe,
    #[serde(rename = "noctalia")]
    Noctalia,
    #[serde(rename = "topo_drift")]
    TopoDrift,
    #[serde(rename = "white_sakura")]
    WhiteSakura,
    #[serde(rename = "event_horizon")]
    EventHorizon,
    #[serde(rename = "paper_tide")]
    PaperTide,
    #[serde(rename = "video")]
    Video,
}

impl Theme {
    pub const ALL: &'static [Self] = &[
        Self::Monochrome,
        Self::MacTahoe,
        Self::Noctalia,
        Self::TopoDrift,
        Self::WhiteSakura,
        Self::EventHorizon,
        Self::PaperTide,
        #[cfg(target_os = "linux")]
        Self::Video,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Monochrome => "Monochrome",
            Self::MacTahoe => "Mac Tahoe",
            Self::Noctalia => "Noctalia",
            Self::TopoDrift => "Topo Drift",
            Self::WhiteSakura => "White Sakura",
            Self::EventHorizon => "Event Horizon",
            Self::PaperTide => "Paper Tide",
            Self::Video => "Video",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::Monochrome => "monochrome",
            Self::MacTahoe => "mac-tahoe",
            Self::Noctalia => "noctalia",
            Self::TopoDrift
            | Self::WhiteSakura
            | Self::EventHorizon
            | Self::PaperTide
            | Self::Video => "scenery",
        }
    }

    fn logo_tone(self) -> LogoTone {
        let (filter, glow) = match self {
            Self::Monochrome | Self::Video => {
                ("brightness(1)", "0 0 22px rgba(255, 255, 255, 0.16)")
            }
            Self::MacTahoe => (
                "invert(0.84) sepia(0.35) hue-rotate(185deg)",
                "0 6px 14px rgba(20, 22, 30, 0.28)",
            ),
            Self::Noctalia => (
                "brightness(0.78) sepia(1) hue-rotate(205deg) saturate(1.5)",
                "0 0 24px rgba(170, 150, 255, 0.24)",
            ),
            Self::TopoDrift => (
                "brightness(0.92) sepia(0.16) hue-rotate(170deg)",
                "0 0 22px rgba(205, 220, 235, 0.16)",
            ),
            Self::WhiteSakura => (
                "brightness(0.92) sepia(0.32) hue-rotate(290deg)",
                "0 0 24px rgba(255, 220, 232, 0.2)",
            ),
            Self::EventHorizon => (
                "brightness(0.92) sepia(0.28) hue-rotate(345deg)",
                "0 0 30px rgba(255, 226, 190, 0.24)",
            ),
            Self::PaperTide => (
                "brightness(0.86) sepia(0.3)",
                "0 8px 18px rgba(0, 0, 0, 0.4)",
            ),
        };
        LogoTone { filter, glow }
    }

    pub fn scenery(self) -> Option<Scenery> {
        match self {
            Self::Monochrome | Self::MacTahoe | Self::Noctalia | Self::Video => None,
            Self::TopoDrift => Some(Scenery::TopoDrift),
            Self::WhiteSakura => Some(Scenery::WhiteSakura),
            Self::EventHorizon => Some(Scenery::EventHorizon),
            Self::PaperTide => Some(Scenery::PaperTide),
        }
    }
}

struct LogoTone {
    filter: &'static str,
    glow: &'static str,
}

impl LogoTone {
    fn css(&self) -> String {
        let Self { filter, glow } = self;
        format!(
            ".app-icon.player-icon {{ filter: {filter}; }}
             .client-surface .app-icon.player-icon {{ filter: {filter} drop-shadow({glow}); }}"
        )
    }
}

pub struct ThemeProvider {
    css: gtk::CssProvider,
    selected: std::cell::Cell<(Theme, AppFont)>,
}

pub fn install() -> std::rc::Rc<ThemeProvider> {
    let provider = std::rc::Rc::new(ThemeProvider {
        css: gtk::CssProvider::new(),
        selected: std::cell::Cell::default(),
    });
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider.css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    if let Some(settings) = gtk::Settings::default() {
        let weak = std::rc::Rc::downgrade(&provider);
        settings.connect_gtk_enable_animations_notify(move |_| {
            if let Some(provider) = weak.upgrade() {
                let (theme, font) = provider.selected.get();
                apply(&provider, theme, font);
            }
        });
    }
    provider
}

pub fn apply(provider: &ThemeProvider, theme: Theme, font: AppFont) {
    provider.selected.set((theme, font));
    adw::StyleManager::default().set_color_scheme(if theme == Theme::MacTahoe {
        adw::ColorScheme::ForceLight
    } else {
        adw::ColorScheme::ForceDark
    });
    let mut css = include_str!("styles/monochrome.css").to_owned();
    if theme == Theme::MacTahoe {
        css.push_str(include_str!("styles/mac_tahoe.css"));
    }
    if theme == Theme::Noctalia {
        css.push_str(include_str!("styles/noctalia.css"));
    }
    if theme.css_class() == "scenery" {
        css.push_str(include_str!("styles/scenery.css"));
    }
    if font == AppFont::Wide {
        css.push_str(include_str!("styles/wide_font.css"));
    }
    css.push_str(&theme.logo_tone().css());
    css.push_str(include_str!("styles/play_hover.css"));
    if gtk::Settings::default().is_some_and(|s| !s.is_gtk_enable_animations()) {
        css.push_str(
            "* { transition: none; animation: none; }
             .client-surface button.play-launch.pill:not(.flat):not(.link):not(.tab),
             .client-surface button.play-launch.pill label,
             .client-surface button.play-launch.pill image { transition: none; }",
        );
    }
    css.push_str(include_str!("styles/window_controls.css"));
    provider.css.load_from_string(&css);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn themes_preserve_legacy_preferences_and_roundtrip() {
        for name in ["monochrome", "grid", "adwaita"] {
            assert_eq!(
                serde_json::from_str::<Theme>(&format!("\"{name}\"")).unwrap(),
                Theme::Monochrome
            );
        }
        for theme in Theme::ALL {
            assert_eq!(
                serde_json::from_str::<Theme>(&serde_json::to_string(theme).unwrap()).unwrap(),
                *theme
            );
        }
    }
}
