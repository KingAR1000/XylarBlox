#[cfg(target_os = "linux")]
use crate::backend::Shortcut;
use crate::backend::{self, Handler};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

pub fn integration_section(state: &AppState) -> gtk::Box {
    let handlers_group = adw::PreferencesGroup::builder()
        .title("Default app")
        .description("Choose what your system hands over to XylarBlox.")
        .build();
    for handler in Handler::ALL {
        handlers_group.add(&handler_row(state, handler));
    }

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    #[cfg(target_os = "linux")]
    section.append(&shortcuts_group(state));
    section.append(&handlers_group);

    section
}

#[cfg(target_os = "linux")]
fn shortcuts_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Shortcuts")
        .description(
            "Put launchers in your app menu. The Roblox ones skip this window and go right into the game.",
        )
        .build();
    for shortcut in Shortcut::ALL {
        group.add(&shortcut_row(state, shortcut));
    }
    group
}

fn handler_row(state: &AppState, handler: Handler) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder()
        .title(handler.title())
        .subtitle(handler.description())
        .active(backend::handler_is_enabled(handler))
        .build();

    row.connect_active_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            if row.is_active() == backend::handler_is_enabled(handler) {
                return;
            }
            backend::set_handler_enabled(&state, handler, row.is_active());
            row.set_active(backend::handler_is_enabled(handler));
        }
    ));

    row
}

#[cfg(target_os = "linux")]
fn shortcut_row(state: &AppState, shortcut: Shortcut) -> adw::ActionRow {
    let button = gtk::Button::builder().valign(gtk::Align::Center).build();

    let entry = shortcut.entry();
    let row = adw::ActionRow::builder()
        .title(entry.name)
        .subtitle(entry.description)
        .build();
    row.add_suffix(&button);

    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            if backend::has_shortcut(shortcut) {
                backend::remove_shortcut(&state, shortcut);
            } else {
                backend::add_shortcut(&state, shortcut);
            }
            show_whether_added(button, shortcut);
        }
    ));
    show_whether_added(&button, shortcut);

    row
}

#[cfg(target_os = "linux")]
fn show_whether_added(button: &gtk::Button, shortcut: Shortcut) {
    if backend::has_shortcut(shortcut) {
        button.set_label("Remove");
        button.remove_css_class("suggested-action");
    } else {
        button.set_label("Add");
        button.add_css_class("suggested-action");
    }
}
