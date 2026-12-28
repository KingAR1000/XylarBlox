use super::Choice;
use crate::localization::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxProcessPriority")]
#[serde(rename_all = "snake_case")]
pub enum ProcessPriority {
    #[default]
    Normal,
    AboveNormal,
    High,
}

impl Choice for ProcessPriority {
    const ALL: &'static [Self] = &[Self::Normal, Self::AboveNormal, Self::High];

    fn label(self) -> &'static str {
        match self {
            Self::Normal => tr("Normal"),
            Self::AboveNormal => tr("Above normal"),
            Self::High => tr("High"),
        }
    }
}
