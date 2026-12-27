use crate::state::Client;
use adw::prelude::*;

const STAY_RESPONSE: &str = "stay";
const SWITCH_RESPONSE: &str = "switch";

pub fn ask_before_switching(
    parent: &impl IsA<gtk::Widget>,
    running: Client,
    destination: &str,
    on_answer: impl FnOnce(bool) + 'static,
) {
    let running = running.name();
    let dialog = adw::AlertDialog::builder()
        .heading(format!("{running} is already open"))
        .body(format!(
            "XylarBlox can close it and open {destination} instead. Whatever you haven't saved is lost."
        ))
        .build();
    dialog.add_response(STAY_RESPONSE, "Stay here");
    dialog.add_response(SWITCH_RESPONSE, "Close and open");
    dialog.set_response_appearance(SWITCH_RESPONSE, adw::ResponseAppearance::Destructive);
    dialog.set_close_response(STAY_RESPONSE);
    dialog.choose(Some(parent), gtk::gio::Cancellable::NONE, move |response| {
        on_answer(response == SWITCH_RESPONSE)
    });
}
