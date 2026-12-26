use super::{column, page};
use crate::components::custom_ui::person_details::action;
use crate::components::custom_ui::units::Units;
use crate::components::custom_ui::{label, open_page};
use crate::state::AppState;
use adw::prelude::*;

const ROBLOX_HELP: &str = "https://en.help.roblox.com/hc/en-us";
const CONTROLS: [(&str, &str); 10] = [
    ("Move", "W A S D"),
    ("Jump", "Space"),
    ("Look around", "Right mouse button"),
    ("Zoom", "Mouse wheel, I and O"),
    ("Use a tool", "Left mouse button"),
    ("Pick a tool", "1 – 9"),
    ("Drop a tool", "Backspace"),
    ("Chat", "/"),
    ("Leaderboard", "Tab"),
    ("Close this menu", "Esc"),
];

pub fn help(_: &AppState, _: Units) -> gtk::Widget {
    let content = column();
    for (what, keys) in CONTROLS {
        let what = label(what, "entry-title");
        what.set_hexpand(true);
        let entry = gtk::Box::builder()
            .css_classes(["entry", "control"])
            .build();
        entry.append(&what);
        entry.append(&label(keys, "keys"));
        content.append(&entry);
    }
    let more = action("Roblox Help");
    more.set_halign(gtk::Align::Center);
    more.connect_clicked(|button| open_page(button, ROBLOX_HELP));
    content.append(&more);
    page(&content).upcast()
}
