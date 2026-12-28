use crate::backend;
use crate::components::command_dialog::show_command_dialog;
use crate::localization::tr;
use crate::utils::is_running_in_flatpak;

pub fn controller_access_row() -> Option<adw::SwitchRow> {
    if !is_running_in_flatpak() {
        return None;
    }

    let row = adw::SwitchRow::builder()
        .title(tr("Controllers"))
        .subtitle(tr("Flatpak hides controllers until you grant access."))
        .active(backend::controller_access_is_granted())
        .build();

    row.connect_active_notify(|row| {
        if let Some(command) = backend::controller_access_command(row.is_active()) {
            show_controller_access_dialog(row, row.is_active(), &command);
        }
    });

    Some(row)
}

fn show_controller_access_dialog(row: &adw::SwitchRow, allow_controllers: bool, command: &str) {
    let (heading, body) = if allow_controllers {
        (
            tr("Grant access to controllers"),
            tr("Paste this into a terminal, then reopen XylarBlox to play with a controller:"),
        )
    } else {
        (
            tr("Revoke access to controllers"),
            tr("Paste this into a terminal to hide your devices again, then reopen XylarBlox:"),
        )
    };

    show_command_dialog(row, heading, body, command);
}
