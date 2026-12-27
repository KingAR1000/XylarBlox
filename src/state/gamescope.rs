use super::Choice;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxGameResolution")]
#[serde(rename_all = "snake_case")]
pub enum GameResolution {
    #[default]
    Full,
    Quality,
    Balanced,
    Performance,
}

impl GameResolution {
    pub fn percent(self) -> u32 {
        match self {
            Self::Full => 100,
            Self::Quality => 77,
            Self::Balanced => 67,
            Self::Performance => 50,
        }
    }
}

impl Choice for GameResolution {
    const ALL: &'static [Self] = &[Self::Full, Self::Quality, Self::Balanced, Self::Performance];

    fn label(self) -> &'static str {
        match self {
            Self::Full => "Same as the screen",
            Self::Quality => "77%, nearly as sharp",
            Self::Balanced => "67%, balanced",
            Self::Performance => "50%, fastest",
        }
    }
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
}

impl Upscaler {
    pub fn gamescope_name(self) -> &'static str {
        match self {
            Self::Fsr => "fsr",
            Self::Nis => "nis",
            Self::Linear => "linear",
            Self::Nearest => "nearest",
        }
    }
}

impl Choice for Upscaler {
    const ALL: &'static [Self] = &[Self::Fsr, Self::Nis, Self::Linear, Self::Nearest];

    fn label(self) -> &'static str {
        match self {
            Self::Fsr => "AMD FSR (sharp)",
            Self::Nis => "NVIDIA NIS (sharp)",
            Self::Linear => "Smooth",
            Self::Nearest => "Pixelated",
        }
    }
}
