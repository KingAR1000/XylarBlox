use super::Choice;
use crate::localization::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxRenderer")]
pub enum Renderer {
    #[default]
    #[serde(rename = "automatic", alias = "metal")]
    Automatic,
    #[serde(rename = "metal_through_vulkan")]
    Metal,
    #[serde(rename = "opengl")]
    OpenGl,
}

impl Choice for Renderer {
    const ALL: &'static [Self] = &[Self::Automatic, Self::Metal, Self::OpenGl];

    fn label(self) -> &'static str {
        match self {
            Self::Automatic => tr("Automatic"),
            Self::Metal => tr("Metal (via Vulkan)"),
            Self::OpenGl => "OpenGL",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxPresentationMode")]
#[serde(rename_all = "snake_case")]
pub enum PresentationMode {
    #[default]
    Default,
    Immediate,
    Fifo,
    FifoRelaxed,
    Mailbox,
}

impl Choice for PresentationMode {
    const ALL: &'static [Self] = &[
        Self::Default,
        Self::Immediate,
        Self::Fifo,
        Self::FifoRelaxed,
        Self::Mailbox,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Default => tr("Default"),
            Self::Immediate => tr("Immediate (no V-Sync)"),
            Self::Fifo => tr("FIFO (V-Sync)"),
            Self::FifoRelaxed => tr("FIFO relaxed (adaptive V-Sync)"),
            Self::Mailbox => "Mailbox",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxSwapInterval")]
#[serde(rename_all = "snake_case")]
pub enum SwapInterval {
    #[default]
    Default,
    Immediate,
    VSync,
    AdaptiveVSync,
}

impl Choice for SwapInterval {
    const ALL: &'static [Self] = &[
        Self::Default,
        Self::Immediate,
        Self::VSync,
        Self::AdaptiveVSync,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Default => tr("Default"),
            Self::Immediate => tr("Immediate (no V-Sync)"),
            Self::VSync => "V-Sync",
            Self::AdaptiveVSync => tr("Adaptive V-Sync"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, glib::Enum)]
#[enum_type(name = "XylarBloxVrRefreshRate")]
#[serde(rename_all = "snake_case")]
pub enum VrRefreshRate {
    #[default]
    HeadsetDecides,
    Hz72,
    Hz80,
    Hz90,
    Hz120,
    Hz144,
}

impl VrRefreshRate {
    pub fn hertz(self) -> u32 {
        match self {
            Self::HeadsetDecides => 0,
            Self::Hz72 => 72,
            Self::Hz80 => 80,
            Self::Hz90 => 90,
            Self::Hz120 => 120,
            Self::Hz144 => 144,
        }
    }
}

impl Choice for VrRefreshRate {
    const ALL: &'static [Self] = &[
        Self::HeadsetDecides,
        Self::Hz72,
        Self::Hz80,
        Self::Hz90,
        Self::Hz120,
        Self::Hz144,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::HeadsetDecides => tr("Leave it to the headset"),
            Self::Hz72 => "72 Hz",
            Self::Hz80 => "80 Hz",
            Self::Hz90 => "90 Hz",
            Self::Hz120 => "120 Hz",
            Self::Hz144 => "144 Hz",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxTitleBar")]
#[serde(rename_all = "snake_case")]
pub enum TitleBar {
    #[default]
    MacStyle,
    System,
}

impl Choice for TitleBar {
    const ALL: &'static [Self] = &[Self::MacStyle, Self::System];

    fn label(self) -> &'static str {
        match self {
            Self::MacStyle => tr("Mac-style"),
            Self::System => tr("System"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxCommandKey")]
#[serde(rename_all = "snake_case")]
pub enum CommandKey {
    #[default]
    Super,
    Ctrl,
    Alt,
}

impl Choice for CommandKey {
    const ALL: &'static [Self] = &[Self::Super, Self::Ctrl, Self::Alt];

    fn label(self) -> &'static str {
        match self {
            Self::Super => "Super",
            Self::Ctrl => "Ctrl",
            Self::Alt => "Alt",
        }
    }
}
