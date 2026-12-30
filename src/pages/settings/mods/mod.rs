mod cursors;
mod folder;
mod set_aside;
#[cfg(not(windows))]
mod sounds;
mod typography;

use crate::state::AppState;
use adw::prelude::*;
use cursors::cursors_group;
use folder::folder_group;
use set_aside::set_aside_group;
#[cfg(not(windows))]
use sounds::sounds_group;
use typography::typography_group;

pub fn mods_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    #[cfg(target_os = "linux")]
    {
        let sounds = sounds_group(state);
        crate::pages::settings::bound_rows::show_for(
            crate::state::Runtime::Rosemary,
            &sounds,
            state,
        );
        section.append(&sounds);
    }
    section.append(&cursors_group(state));
    section.append(&typography_group(state));
    let folder = folder_group(state);
    let set_aside = set_aside_group();
    #[cfg(target_os = "linux")]
    {
        use crate::pages::settings::bound_rows::show_for;
        use crate::state::Runtime;
        show_for(Runtime::Rosemary, &folder, state);
        show_for(Runtime::Rosemary, &set_aside, state);
        let android = folder::android_folder_group(state);
        show_for(Runtime::Android, &android, state);
        section.append(&android);
    }
    section.append(&folder);
    section.append(&set_aside);
    section
}
