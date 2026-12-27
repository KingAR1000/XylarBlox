use crate::state::{AppState, Theme};
use adw::prelude::*;

pub fn settings_page(state: &AppState) -> gtk::Widget {
    let stack = adw::ViewStack::builder()
        .hexpand(true)
        .vexpand(true)
        .build();
    let general = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let group = adw::PreferencesGroup::builder().title("XylarBlox").build();
    group.add(&super::bound_rows::choice_row::<Theme>(
        state,
        "theme",
        "App theme",
    ));
    general.append(&group);
    general.append(&super::displays::display_group());
    stack.add_titled_with_icon(
        &crate::utils::scrollable(&general),
        Some("general"),
        "General",
        "preferences-system-symbolic",
    );
    stack.add_titled_with_icon(
        &crate::utils::scrollable(&super::roblox_settings::roblox_settings_section(state)),
        Some("roblox"),
        "Roblox",
        "video-display-symbolic",
    );
    crate::shell::settings(&stack, || {})
}
