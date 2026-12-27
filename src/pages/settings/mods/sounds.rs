use crate::pages::settings::bound_rows::switch_row;
use crate::state::AppState;
use adw::prelude::*;

pub fn sounds_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Sounds").build();
    group.add(&switch_row(
        state,
        "old-character-sounds",
        "Old-school footsteps",
    ));
    group
}
