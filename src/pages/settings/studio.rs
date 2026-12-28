#[cfg(target_os = "linux")]
use super::ai_tools::ai_tools_group;
#[cfg(target_os = "linux")]
use super::bound_rows::named_choice_row;
use super::custom_flags::{FlagsFor, custom_flags_group};
#[cfg(target_os = "linux")]
use super::environment_variables::environment_variables_group;
#[cfg(target_os = "linux")]
use super::launch_wrapper::launch_wrapper_group;
use crate::localization::tr;
use crate::state::AppState;
use adw::prelude::*;

pub fn studio_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    #[cfg(target_os = "linux")]
    section.append(&runner_group(state));
    #[cfg(target_os = "linux")]
    section.append(&ai_tools_group(state));
    #[cfg(target_os = "linux")]
    section.append(&launch_wrapper_group(state, "studio-launch-wrapper"));
    #[cfg(target_os = "linux")]
    section.append(&environment_variables_group(
        state,
        "studio-environment-variables",
    ));
    section.append(&custom_flags_group(state, FlagsFor::Studio));
    section
}

#[cfg(target_os = "linux")]
fn runner_group(state: &AppState) -> adw::PreferencesGroup {
    let runner_row = named_choice_row(
        state,
        "studio-runner",
        "available-studio-runners",
        tr("Runner"),
        None,
    );
    runner_row.set_subtitle(tr("Which Rosemary build starts Studio."));

    let runner_group = adw::PreferencesGroup::builder()
        .title("Roblox Studio")
        .description(tr("Only for Studio. All other settings count for both."))
        .build();
    runner_group.add(&runner_row);
    runner_group
}
