use super::Choice;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxAppFont")]
#[serde(rename_all = "snake_case")]
pub enum AppFont {
    #[default]
    FromTheme,
    Wide,
}

impl Choice for AppFont {
    const ALL: &'static [Self] = &[Self::FromTheme, Self::Wide];

    fn label(self) -> &'static str {
        match self {
            Self::FromTheme => "Default",
            Self::Wide => "Wide",
        }
    }
}
