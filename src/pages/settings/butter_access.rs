use crate::backend;
use crate::components::command_dialog::show_command_dialog;
use adw::prelude::*;

pub fn butter_access_row() -> Option<adw::ActionRow> {
    let command = backend::missing_butter_access()?;

    let button = gtk::Button::builder()
        .label("Instructions")
        .valign(gtk::Align::Center)
        .build();
    let row = adw::ActionRow::builder()
        .title("Using Butter?")
        .subtitle("Flatpak keeps Butter's runners hidden until you grant access.")
        .build();
    row.add_suffix(&button);

    button.connect_clicked(move |button| {
        show_command_dialog(
            button,
            "Grant access to Butter's runners",
            "Paste this into a terminal, then reopen XylarBlox to see Butter's runners:",
            &command,
        );
    });

    Some(row)
}
