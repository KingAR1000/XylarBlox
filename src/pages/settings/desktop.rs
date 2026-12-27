use super::advanced::advanced_section;
#[cfg(target_os = "linux")]
use super::experimental::experimental_section;
use super::general::general_section;
use super::integration::integration_section;
use super::mods::mods_section;
use super::privacy::privacy_section;
use super::roblox_settings::roblox_settings_section;
use super::studio::studio_section;
#[cfg(target_os = "linux")]
use super::vr::vr_section;
use crate::state::AppState;
use crate::utils::{is_running_in_flatpak, scrollable_filled_once_shown};
use adw::prelude::*;

pub fn settings_page(state: &AppState) -> gtk::Widget {
    let stack = adw::ViewStack::new();
    stack.set_vexpand(true);

    stack.add_titled_with_icon(
        &section_page(state, general_section),
        Some("general"),
        "General",
        "preferences-system-symbolic",
    );
    stack.add_titled_with_icon(
        &section_page(state, privacy_section),
        Some("privacy"),
        "Privacy",
        "security-high-symbolic",
    );
    let roblox = stack.add_titled_with_icon(
        &section_page(state, roblox_settings_section),
        Some("roblox"),
        "Roblox",
        "video-display-symbolic",
    );
    stack.add_titled_with_icon(
        &section_page(state, mods_section),
        Some("mods"),
        "Mods",
        "application-x-addon-symbolic",
    );
    #[cfg(target_os = "linux")]
    stack.add_titled_with_icon(
        &section_page(state, vr_section),
        Some("vr"),
        "VR",
        "input-gaming-symbolic",
    );
    stack.add_titled_with_icon(
        &section_page(state, studio_section),
        Some("studio"),
        "Studio",
        "applications-engineering-symbolic",
    );
    if !is_running_in_flatpak() {
        stack.add_titled_with_icon(
            &section_page(state, integration_section),
            Some("integration"),
            "Integration",
            "view-app-grid-symbolic",
        );
    }
    #[cfg(target_os = "linux")]
    stack.add_titled_with_icon(
        &section_page(state, experimental_section),
        Some("experimental"),
        "Experimental Features",
        "applications-science-symbolic",
    );
    let advanced_content = section_page(state, advanced_section);
    stack.add_titled_with_icon(
        &advanced_content,
        Some("advanced"),
        "Advanced",
        "preferences-other-symbolic",
    );

    let advanced_page = stack.page(&advanced_content);
    state
        .bind_property("advanced-settings-visible", &advanced_page, "visible")
        .sync_create()
        .build();

    state
        .bind_property("advanced-settings-visible", &roblox, "visible")
        .sync_create()
        .build();

    stack.set_hexpand(true);

    crate::shell::settings(&stack)
}

fn section_page(state: &AppState, section: fn(&AppState) -> gtk::Box) -> gtk::ScrolledWindow {
    let state = state.clone();
    scrollable_filled_once_shown(move || section(&state))
}
