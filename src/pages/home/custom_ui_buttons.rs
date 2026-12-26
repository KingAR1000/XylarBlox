use crate::custom_ui::Interface;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

pub fn custom_ui_buttons(state: &AppState) -> gtk::Box {
    let buttons = gtk::Box::builder()
        .spacing(6)
        .halign(gtk::Align::Center)
        .build();
    for interface in Interface::ALL {
        let button = gtk::Button::builder()
            .label(interface.name())
            .action_name(interface.action())
            .css_classes(["flat"])
            .build();
        state.follow_properties(
            &["custom-ui", "custom-ui-menu", "custom-ui-in-game"],
            glib::clone!(
                #[weak]
                button,
                move |state| button.set_visible(interface.is_enabled(state))
            ),
        );
        buttons.append(&button);
    }
    state
        .bind_property("custom-ui", &buttons, "visible")
        .sync_create()
        .build();
    buttons
}
