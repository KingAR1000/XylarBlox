use super::{column, page};
use crate::components::custom_ui::units::Units;
use crate::pages::settings::roblox_settings_section;
use crate::state::AppState;
use adw::prelude::*;

pub fn settings(state: &AppState, _: Units) -> gtk::Widget {
    let content = column();
    content.append(&roblox_settings_section(state));
    page(&content).upcast()
}
