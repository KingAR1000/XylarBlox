use super::Choice;
use crate::localization::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxAndroidFramePacing")]
#[serde(rename_all = "snake_case")]
pub enum AndroidFramePacing {
    #[default]
    Automatic,
    VSync,
    AdaptiveVSync,
    Immediate,
}

impl Choice for AndroidFramePacing {
    const ALL: &'static [Self] = &[
        Self::Automatic,
        Self::VSync,
        Self::AdaptiveVSync,
        Self::Immediate,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Automatic => tr("Automatic"),
            Self::VSync => tr("FIFO (V-Sync)"),
            Self::AdaptiveVSync => tr("FIFO relaxed (adaptive V-Sync)"),
            Self::Immediate => tr("Immediate (no V-Sync)"),
        }
    }
}

impl AndroidFramePacing {
    pub fn engine_value(self) -> Option<&'static str> {
        match self {
            Self::Automatic => None,
            Self::VSync => Some("fifo"),
            Self::AdaptiveVSync => Some("fifo-relaxed"),
            Self::Immediate => Some("immediate"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxAndroidGraphics")]
#[serde(rename_all = "snake_case")]
pub enum AndroidGraphics {
    #[default]
    Automatic,
    Vulkan,
    #[serde(rename = "opengl_es")]
    OpenGlEs,
}

impl Choice for AndroidGraphics {
    const ALL: &'static [Self] = &[Self::Automatic, Self::Vulkan, Self::OpenGlEs];

    fn label(self) -> &'static str {
        match self {
            Self::Automatic => tr("Automatic"),
            Self::Vulkan => "Vulkan",
            Self::OpenGlEs => "OpenGL ES",
        }
    }
}

impl AndroidGraphics {
    pub fn engine_value(self) -> Option<&'static str> {
        match self {
            Self::Automatic => None,
            Self::Vulkan => Some("vulkan"),
            Self::OpenGlEs => Some("gles"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxAndroidSoundDelay")]
#[serde(rename_all = "snake_case")]
pub enum AndroidSoundDelay {
    #[default]
    Normal,
    Short,
    Shortest,
}

impl Choice for AndroidSoundDelay {
    const ALL: &'static [Self] = &[Self::Normal, Self::Short, Self::Shortest];

    fn label(self) -> &'static str {
        match self {
            Self::Normal => tr("Normal"),
            Self::Short => tr("Short"),
            Self::Shortest => tr("Shortest"),
        }
    }
}

impl AndroidSoundDelay {
    pub fn engine_value(self) -> Option<&'static str> {
        match self {
            Self::Normal => None,
            Self::Short => Some("512"),
            Self::Shortest => Some("256"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxAndroidTitleBar")]
#[serde(rename_all = "snake_case")]
pub enum AndroidTitleBar {
    #[default]
    Normal,
    Compact,
    Hidden,
}

impl Choice for AndroidTitleBar {
    const ALL: &'static [Self] = &[Self::Normal, Self::Compact, Self::Hidden];

    fn label(self) -> &'static str {
        match self {
            Self::Normal => tr("Normal"),
            Self::Compact => tr("Compact"),
            Self::Hidden => tr("Hidden"),
        }
    }
}

impl AndroidTitleBar {
    pub fn engine_value(self) -> Option<&'static str> {
        match self {
            Self::Normal => None,
            Self::Compact => Some("compact"),
            Self::Hidden => Some("hidden"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxAndroidBackground")]
#[serde(rename_all = "snake_case")]
pub enum AndroidBackground {
    #[default]
    SlowsWhenHidden,
    SlowsWhenUnfocused,
    KeepsItsSpeed,
}

impl Choice for AndroidBackground {
    const ALL: &'static [Self] = &[
        Self::SlowsWhenHidden,
        Self::SlowsWhenUnfocused,
        Self::KeepsItsSpeed,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::SlowsWhenHidden => tr("When it's hidden"),
            Self::SlowsWhenUnfocused => tr("When I use another window"),
            Self::KeepsItsSpeed => tr("Never"),
        }
    }
}

impl AndroidBackground {
    pub fn engine_value(self) -> Option<&'static str> {
        match self {
            Self::SlowsWhenHidden => None,
            Self::SlowsWhenUnfocused => Some("unfocused"),
            Self::KeepsItsSpeed => Some("off"),
        }
    }
}
