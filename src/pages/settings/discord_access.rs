use crate::backend::{self, MissingDiscordAccess};
use crate::components::command_dialog::show_command_dialog;

pub fn ask_for_discord_access_when_turned_on(row: &adw::SwitchRow) {
    row.connect_active_notify(|row| {
        if row.is_active()
            && let Some(missing) = backend::missing_discord_access()
        {
            show_discord_access_dialog(row, &missing);
        }
    });
}

fn show_discord_access_dialog(row: &adw::SwitchRow, missing: &MissingDiscordAccess) {
    let found = if missing.discords.is_empty() {
        "No Discord app is open, so the command covers all supported ones. Open yours and try again to cover just that one."
            .to_owned()
    } else {
        format!(
            "{} is open, but Flatpak blocks the connection.",
            missing.discords.join(" and ")
        )
    };

    show_command_dialog(
        row,
        "Grant access to Discord",
        &format!("{found} Paste this into a terminal, then reopen XylarBlox:"),
        &missing.command,
    );
}
