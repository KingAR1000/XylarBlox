use super::Choice;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxRuntime")]
#[serde(rename_all = "snake_case")]
pub enum Runtime {
    #[default]
    Rosemary,
    Android,
}

impl Choice for Runtime {
    const ALL: &'static [Self] = &[Self::Rosemary, Self::Android];

    fn label(self) -> &'static str {
        match self {
            Self::Rosemary => "Rosemary",
            Self::Android => "Android",
        }
    }
}
