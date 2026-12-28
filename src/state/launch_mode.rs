use super::Choice;
use crate::localization::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxLaunchMode")]
#[serde(rename_all = "snake_case")]
pub enum LaunchMode {
    #[default]
    OpenXylarBlox,
    LaunchRoblox,
}

impl Choice for LaunchMode {
    const ALL: &'static [Self] = &[Self::OpenXylarBlox, Self::LaunchRoblox];

    fn label(self) -> &'static str {
        match self {
            Self::OpenXylarBlox => tr("Show the launcher"),
            Self::LaunchRoblox => tr("Go straight into Roblox"),
        }
    }
}
