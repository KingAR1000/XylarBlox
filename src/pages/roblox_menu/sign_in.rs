use super::{UNITS, title_bar};
use crate::components::custom_ui::label;
use crate::components::custom_ui::sign_in_prompt::sign_in_prompt;
use crate::components::icon::app_icon;
use crate::localization::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;

pub fn sign_in(state: &AppState) -> gtk::Widget {
    let title = label(tr("Sign in first"), "welcome");
    title.set_halign(gtk::Align::Center);
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(UNITS.px(6.0))
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .vexpand(true)
        .build();
    content.append(&app_icon(Client::Player, UNITS.px(64.0)));
    content.append(&title);
    content.append(&sign_in_prompt(state));

    let page = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .hexpand(true)
        .css_classes(["roblox-menu"])
        .build();
    page.append(&title_bar(&[]));
    page.append(&content);
    page.upcast()
}

pub fn is_needed(state: &AppState) -> bool {
    let roblox_refused =
        !state.roblox_people().is_loaded() && !state.roblox_people_problem().is_empty();
    !state.signed_in() || !state.custom_ui_sign_in() || roblox_refused
}
