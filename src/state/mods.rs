use super::Choice;
use crate::localization::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxCursorStyle")]
#[serde(rename_all = "snake_case")]
pub enum CursorStyle {
    #[default]
    #[cfg_attr(windows, serde(alias = "classic2006", alias = "classic2013"))]
    Stock,
    #[cfg(not(windows))]
    Classic2006,
    #[cfg(not(windows))]
    Classic2013,
    PurpleCross,
    Dot,
    Custom,
}

impl Choice for CursorStyle {
    const ALL: &'static [Self] = &[
        Self::Stock,
        #[cfg(not(windows))]
        Self::Classic2006,
        #[cfg(not(windows))]
        Self::Classic2013,
        Self::PurpleCross,
        Self::Dot,
        Self::Custom,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Stock => tr("Default"),
            #[cfg(not(windows))]
            Self::Classic2006 => "2006",
            #[cfg(not(windows))]
            Self::Classic2013 => "2013",
            Self::PurpleCross => tr("Purple crosshair"),
            Self::Dot => tr("Dot"),
            Self::Custom => tr("My own file or folder"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_saved_pointer_still_has_a_place_in_the_list() {
        for saved in ["stock", "classic2006", "classic2013", "purple_cross", "dot"] {
            let style: CursorStyle = serde_json::from_value(saved.into()).unwrap();
            assert_eq!(CursorStyle::at_position(style.position()), Some(style));
        }
    }
}
