use crate::backend::roblox_web;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const WHAT_IS_SHARED: &str = "This needs your Roblox sign-in, which is already saved on this computer. XylarBlox only ever sends it to roblox.com.";
const SIGN_IN_FIRST: &str = "Open Roblox and sign in once, then come back here.";

pub fn sign_in_prompt(state: &AppState) -> gtk::Box {
    let text = super::message("");
    text.set_vexpand(false);
    let button = gtk::Button::builder()
        .css_classes(["primary"])
        .halign(gtk::Align::Center)
        .build();
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| {
            state.set_custom_ui_sign_in(true);
            roblox_web::refresh_people(&state);
        }
    ));

    let prompt = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(16)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .vexpand(true)
        .hexpand(true)
        .css_classes(["sign-in-prompt"])
        .build();
    prompt.append(&text);
    prompt.append(&button);
    super::follow_while_alive(
        &prompt,
        state,
        &["signed-in", "custom-ui-sign-in", "roblox-people-problem"],
        glib::clone!(
            #[weak]
            text,
            #[weak]
            button,
            move |_, state| {
                let problem = state.roblox_people_problem();
                let (message, action) = if !state.signed_in() {
                    (SIGN_IN_FIRST, "")
                } else if !state.custom_ui_sign_in() {
                    (WHAT_IS_SHARED, "Use my Roblox sign-in")
                } else if problem.is_empty() {
                    ("Asking Roblox…", "")
                } else {
                    (problem.as_str(), "Try again")
                };
                text.set_label(message);
                button.set_label(action);
                button.set_visible(!action.is_empty());
            }
        ),
    );
    prompt
}
