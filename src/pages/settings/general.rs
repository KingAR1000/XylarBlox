use super::bound_rows::{choice_row, switch_row};
use super::discord_status::discord_group;
use super::game_mode::game_mode_row;
use super::gamescope::gamescope_group;
use super::performance::performance_group;
use super::rosemary_options::{graphics_group, input_group};
use super::rosemary_runtime::rosemary_runtime_group;
use super::session::session_group;
use super::support::support_group;
use super::updates::launcher_version_row;
use crate::state::{AppFont, AppState, LaunchMode, Theme};
use adw::prelude::*;

pub fn general_section(state: &AppState) -> gtk::Box {
    let group = adw::PreferencesGroup::builder().title("XylarBlox").build();
    group.add(&choice_row::<Theme>(state, "theme", "App theme"));
    let font_row = choice_row::<AppFont>(state, "app-font", "Font");
    font_row.set_subtitle("Wide stretches titles and buttons. Works with every theme");
    group.add(&font_row);

    let launch_mode_row = choice_row::<LaunchMode>(state, "launch-mode", "On startup");
    launch_mode_row.set_subtitle("The tray icon always brings you back here");

    let run_in_background_row = switch_row(state, "run-in-background", "Stay in the tray");
    run_in_background_row.set_subtitle("Closing the window leaves XylarBlox running");

    let advanced_row = switch_row(state, "advanced-settings-visible", "Expert options");
    advanced_row.set_subtitle("Reveals settings that can break things.");

    group.add(&launcher_version_row(state));
    group.add(&launch_mode_row);
    group.add(&run_in_background_row);
    group.add(&advanced_row);

    let performance = performance_group(state);
    performance.add(&game_mode_row(state));

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);
    section.append(&discord_group(state));
    section.append(&rosemary_runtime_group(state));
    section.append(&performance);
    section.append(&graphics_group(state));
    section.append(&gamescope_group(state));
    section.append(&input_group(state));

    section.append(&session_group(state));
    section.append(&support_group(state));

    section
}
