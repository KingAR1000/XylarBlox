use crate::backend;
use crate::localization::{tr, tr_format};
use crate::pages::settings::bound_rows::switch_row;
use crate::state::AppState;
use adw::prelude::*;
use gtk::{gio, glib};

pub fn folder_group(state: &AppState) -> adw::PreferencesGroup {
    let enabled_row = switch_row(state, "custom-mods", tr("Load my files"));
    enabled_row.set_subtitle(tr("Replaces Roblox's files with yours at launch"));

    let group = files_group(state, backend::mods_folder);
    group.add(&enabled_row);
    group
}

#[cfg(target_os = "linux")]
pub fn android_folder_group(state: &AppState) -> adw::PreferencesGroup {
    files_group(state, backend::android_overlay_folder)
}

fn files_group(
    state: &AppState,
    folder: fn() -> std::io::Result<std::path::PathBuf>,
) -> adw::PreferencesGroup {
    let open_button = gtk::Button::builder()
        .label(tr("Open"))
        .valign(gtk::Align::Center)
        .build();
    open_button.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| open_folder(&state, folder())
    ));

    let open_row = adw::ActionRow::builder()
        .title(tr("Your files"))
        .subtitle(tr("Textures, sounds and models go in here"))
        .build();
    open_row.add_suffix(&open_button);

    let group = adw::PreferencesGroup::builder()
        .title(tr("Your own mods"))
        .build();
    group.add(&open_row);
    group
}

fn open_folder(state: &AppState, folder: std::io::Result<std::path::PathBuf>) {
    match folder {
        Ok(directory) => {
            gtk::FileLauncher::new(Some(&gio::File::for_path(directory))).launch(
                gtk::Window::NONE,
                gio::Cancellable::NONE,
                |_| {},
            );
        }
        Err(error) => state.report_error(&tr_format!(
            "The modifications folder didn't open: {error}",
            error = error
        )),
    }
}
