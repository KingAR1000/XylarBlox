use super::bound_rows::switch_row;
use crate::backend::roblox_web;
use crate::custom_ui::Interface;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const WHAT_IT_IS: &str = "Two windows drawn by XylarBlox that you can use next to Roblox. Roblox itself isn't changed, so turning this off leaves nothing behind.";

pub fn experimental_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&custom_ui_group(state));
    section.append(&shortcut_group(state));
    section.append(&undo_group(state));
    section.set_margin_bottom(12);
    section
}

fn custom_ui_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Custom Roblox UI (BETA)")
        .description(WHAT_IT_IS)
        .build();
    group.add(&switch_row(state, "custom-ui", "Enable Custom UI"));

    let menu = switch_row(state, "custom-ui-menu", "Enable Menu UI");
    menu.set_subtitle("People, settings, captures, reporting and help");
    let in_game = switch_row(state, "custom-ui-in-game", "Enable In-Game UI");
    in_game.set_subtitle("Your avatar, friends, games and the Marketplace");
    for (row, interface) in [(&menu, Interface::Menu), (&in_game, Interface::InGame)] {
        let open = gtk::Button::builder()
            .label("Open")
            .valign(gtk::Align::Center)
            .action_name(interface.action())
            .build();
        state.follow_properties(
            &["custom-ui", "custom-ui-menu", "custom-ui-in-game"],
            glib::clone!(
                #[weak]
                open,
                move |state| open.set_visible(interface.is_enabled(state))
            ),
        );
        row.add_prefix(&open);
        only_while_enabled(row, state);
        group.add(row);
    }

    let sign_in = switch_row(state, "custom-ui-sign-in", "Use my Roblox sign-in");
    sign_in.set_subtitle(
        "Needed for your friends and avatar. It's the session Roblox saved here, and it's only sent to roblox.com",
    );
    only_while_enabled(&sign_in, state);
    group.add(&sign_in);
    state.connect_properties_notify(&["custom-ui", "custom-ui-sign-in"], |state| {
        roblox_web::refresh_people(state);
    });
    group
}

fn shortcut_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Keyboard shortcuts")
        .description("Give these commands a key in your desktop's settings. The same key opens and closes the window.")
        .build();
    for interface in Interface::ALL {
        let command = format!("xylarblox --{}", interface.option());
        let copy = gtk::Button::builder()
            .icon_name("edit-copy-symbolic")
            .tooltip_text("Copy")
            .css_classes(["flat"])
            .valign(gtk::Align::Center)
            .build();
        let row = adw::ActionRow::builder()
            .title(interface.name())
            .subtitle(&command)
            .subtitle_selectable(true)
            .build();
        copy.connect_clicked(move |button| button.clipboard().set_text(&command));
        row.add_suffix(&copy);
        group.add(&row);
    }
    only_while_enabled(&group, state);
    group
}

fn undo_group(state: &AppState) -> adw::PreferencesGroup {
    let restore = adw::ButtonRow::builder()
        .title("Restore Original UI")
        .build();
    restore.connect_activated(glib::clone!(
        #[strong]
        state,
        move |_| state.set_custom_ui(false)
    ));
    only_while_enabled(&restore, state);

    let reset = adw::ButtonRow::builder()
        .title("Reset Configuration")
        .build();
    reset.connect_activated(glib::clone!(
        #[strong]
        state,
        move |_| state.reset_custom_ui()
    ));

    let group = adw::PreferencesGroup::builder()
        .description("Restoring closes both windows and turns the feature off. Resetting also forgets every choice you made here.")
        .build();
    group.add(&restore);
    group.add(&reset);
    group
}

fn only_while_enabled(widget: &impl IsA<gtk::Widget>, state: &AppState) {
    state
        .bind_property("custom-ui", widget, "sensitive")
        .sync_create()
        .build();
}
