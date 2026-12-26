use super::{column, page};
use crate::components::custom_ui::person_details::action;
use crate::components::custom_ui::units::Units;
use crate::components::custom_ui::{follow_while_alive, label, open_page};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const ROBLOX_SUPPORT: &str = "https://www.roblox.com/support";
const XYLARBLOX_ISSUES: &str = "https://github.com/XylarBloxHQ/XylarBlox/issues/new";

pub fn report(state: &AppState, _: Units) -> gtk::Widget {
    let content = column();

    let game = action("Open game page");
    game.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| open_page(
            button,
            &format!(
                "https://www.roblox.com/games/{}",
                state.current_server().place_id
            )
        )
    ));
    follow_while_alive(&game, state, &["current-server"], |button, state| {
        button.set_sensitive(state.current_server().is_joined());
    });
    content.append(&entry(
        "Report the game you're in",
        "Its page on roblox.com has Report in the ⋯ menu.",
        &game,
    ));

    let people = action("Show people");
    people.connect_clicked(|button| {
        if let Some(stack) = button
            .ancestor(gtk::Stack::static_type())
            .and_downcast::<gtk::Stack>()
            && let Some(tabs) = stack.prev_sibling()
            && let Some(first_tab) = tabs.first_child().and_downcast::<gtk::ToggleButton>()
        {
            first_tab.set_active(true);
        }
    });
    content.append(&entry(
        "Report a friend",
        "Use the red button next to their name.",
        &people,
    ));

    for (title, description, button, address) in [
        (
            "Something wrong on Roblox",
            "Roblox's own support handles accounts, payments and moderation.",
            "Contact Roblox",
            ROBLOX_SUPPORT,
        ),
        (
            "Something wrong in XylarBlox",
            "Tell us what happened and we'll look into it.",
            "Report a problem",
            XYLARBLOX_ISSUES,
        ),
    ] {
        let button = action(button);
        button.connect_clicked(move |button| open_page(button, address));
        content.append(&entry(title, description, &button));
    }
    page(&content).upcast()
}

fn entry(title: &str, description: &str, button: &gtk::Button) -> gtk::Box {
    let words = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .build();
    words.append(&label(title, "entry-title"));
    let description = label(description, "entry-description");
    description.set_wrap(true);
    description.set_ellipsize(gtk::pango::EllipsizeMode::None);
    words.append(&description);
    button.set_valign(gtk::Align::Center);

    let entry = gtk::Box::builder().css_classes(["entry"]).build();
    entry.append(&words);
    entry.append(button);
    entry
}
