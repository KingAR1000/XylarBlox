use crate::localization::tr;
use crate::pages::settings::bound_rows::switch_row;
use crate::state::AppState;
use adw::prelude::*;

pub fn sounds_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Sounds")).build();
    group.add(&switch_row(
        state,
        "old-character-sounds",
        tr("Old-school footsteps"),
    ));
    group
}
