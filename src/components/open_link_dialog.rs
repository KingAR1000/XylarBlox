use crate::localization::{tr, tr_format};
use adw::prelude::*;

const IGNORE_RESPONSE: &str = "ignore";
const OPEN_RESPONSE: &str = "open";

pub fn ask_before_opening_link(
    parent: &impl IsA<gtk::Widget>,
    destination: &str,
    on_answer: impl FnOnce(bool) + 'static,
) {
    let dialog = adw::AlertDialog::builder()
        .heading(tr("Open this Roblox link?"))
        .body(tr_format!("A website or another app wants to open {destination}. Continue only if you just clicked it yourself.", destination = destination))
        .build();
    dialog.add_response(IGNORE_RESPONSE, tr("Ignore"));
    dialog.add_response(OPEN_RESPONSE, tr("Open"));
    dialog.set_response_appearance(OPEN_RESPONSE, adw::ResponseAppearance::Suggested);
    dialog.set_close_response(IGNORE_RESPONSE);
    dialog.choose(Some(parent), gtk::gio::Cancellable::NONE, move |response| {
        on_answer(response == OPEN_RESPONSE)
    });
}
