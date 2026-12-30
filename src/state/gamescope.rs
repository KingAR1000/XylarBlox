use super::Choice;
use crate::localization::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

pub const AUTOMATIC_SIZE: u32 = 0;
pub const NO_FPS_LIMIT: u32 = 0;
pub const SHARPEST: u32 = 20;
pub const MAX_MOTION_BLUR: u32 = 200;

pub fn motion_blur_off(strength: &u32) -> bool {
    *strength == 0
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxUpscaler")]
#[serde(rename_all = "snake_case")]
pub enum Upscaler {
    #[default]
    Fsr,
    Nis,
    Linear,
    Nearest,
    Pixel,
    Integer,
    Stretch,
}

impl Upscaler {
    pub fn gamescope_options(self) -> &'static [&'static str] {
        match self {
            Self::Fsr => &["-F", "fsr"],
            Self::Nis => &["-F", "nis"],
            Self::Linear => &["-F", "linear"],
            Self::Nearest => &["-F", "nearest"],
            Self::Pixel => &["-F", "pixel"],
            Self::Integer => &["-S", "integer"],
            Self::Stretch => &["-S", "stretch"],
        }
    }

    pub fn can_sharpen(self) -> bool {
        matches!(self, Self::Fsr | Self::Nis)
    }
}

impl Choice for Upscaler {
    const ALL: &'static [Self] = &[
        Self::Fsr,
        Self::Nis,
        Self::Linear,
        Self::Nearest,
        Self::Pixel,
        Self::Integer,
        Self::Stretch,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Fsr => "AMD FSR",
            Self::Nis => "NVIDIA NIS",
            Self::Linear => tr("Linear (smooth)"),
            Self::Nearest => tr("Nearest (blocky)"),
            Self::Pixel => tr("Pixel (clean edges)"),
            Self::Integer => tr("Integer (whole steps)"),
            Self::Stretch => tr("Stretch to fill"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxGamescopeWindow")]
#[serde(rename_all = "snake_case")]
pub enum GamescopeWindow {
    #[default]
    Fullscreen,
    Borderless,
    Windowed,
}

impl GamescopeWindow {
    pub fn gamescope_option(self) -> Option<&'static str> {
        match self {
            Self::Fullscreen => Some("-f"),
            Self::Borderless => Some("-b"),
            Self::Windowed => None,
        }
    }
}

impl Choice for GamescopeWindow {
    const ALL: &'static [Self] = &[Self::Fullscreen, Self::Borderless, Self::Windowed];

    fn label(self) -> &'static str {
        match self {
            Self::Fullscreen => tr("Full screen"),
            Self::Borderless => tr("Borderless"),
            Self::Windowed => tr("Window"),
        }
    }
}
