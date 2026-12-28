use super::bound_rows::switch_row;
use crate::backend;
use crate::components::command_dialog::show_command_dialog;
use crate::localization::{tr, translatable};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const HEADING: &str = translatable("Install GameMode first");

pub fn game_mode_row(state: &AppState) -> adw::SwitchRow {
    let row = switch_row(state, "game-mode", "Feral GameMode");
    row.set_subtitle(
        tr("Asks the system for full speed while you play. Needs the gamemode package from your system"),
    );
    row.connect_active_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            if row.is_active() {
                turn_off_if_missing(row, &state);
            }
        }
    ));
    row
}

fn turn_off_if_missing(row: &adw::SwitchRow, state: &AppState) {
    backend::check_game_mode_installed(glib::clone!(
        #[weak]
        row,
        #[strong]
        state,
        move |installed| {
            if !installed {
                state.set_game_mode(false);
                explain_installation(&row);
            }
        }
    ));
}

fn explain_installation(row: &adw::SwitchRow) {
    match backend::game_mode_install_command() {
        Some(command) => show_command_dialog(
            row,
            tr(HEADING),
            tr("Paste this into a terminal, restart the computer, then turn GameMode on here:"),
            &command,
        ),
        None => {
            let dialog = adw::AlertDialog::builder()
                .heading(tr(HEADING))
                .body(tr("Install the gamemode package from your system's software source, then turn GameMode on here."))
                .build();
            dialog.add_response("close", tr("Close"));
            dialog.present(Some(row));
        }
    }
}
