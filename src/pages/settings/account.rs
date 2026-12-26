use crate::backend;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const CANCEL_RESPONSE: &str = "cancel";
const SIGN_OUT_RESPONSE: &str = "sign-out";
const PROPERTIES_THAT_DECIDE_SIGN_OUT: [&str; 2] = ["signed-in", "running"];

pub fn account_group(state: &AppState) -> adw::PreferencesGroup {
    let sign_out_button = gtk::Button::builder()
        .label("Sign out")
        .css_classes(["destructive-action"])
        .valign(gtk::Align::Center)
        .build();
    sign_out_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| confirm_sign_out(button, &state)
    ));

    let row = adw::ActionRow::builder().title("Roblox account").build();
    row.add_suffix(&sign_out_button);
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_SIGN_OUT,
        glib::clone!(
            #[weak]
            row,
            #[weak]
            sign_out_button,
            move |state| show_account(&row, &sign_out_button, state)
        ),
    );

    let group = adw::PreferencesGroup::builder().title("Account").build();
    group.add(&row);
    group
}

fn show_account(row: &adw::ActionRow, sign_out_button: &gtk::Button, state: &AppState) {
    row.set_subtitle(if state.signed_in() {
        "You're signed in. The session never leaves this computer"
    } else {
        "Signed out"
    });
    sign_out_button.set_sensitive(state.signed_in() && !state.running());
}

fn confirm_sign_out(button: &gtk::Button, state: &AppState) {
    let dialog = adw::AlertDialog::builder()
        .heading("Leave your Roblox account?")
        .body("The saved session is erased, so Roblox asks you to sign in next time.")
        .build();
    dialog.add_response(CANCEL_RESPONSE, "Cancel");
    dialog.add_response(SIGN_OUT_RESPONSE, "Sign out");
    dialog.set_response_appearance(SIGN_OUT_RESPONSE, adw::ResponseAppearance::Destructive);
    dialog.set_close_response(CANCEL_RESPONSE);

    dialog.connect_response(
        Some(SIGN_OUT_RESPONSE),
        glib::clone!(
            #[strong]
            state,
            move |_, _| backend::sign_out(&state)
        ),
    );
    dialog.present(Some(button));
}
