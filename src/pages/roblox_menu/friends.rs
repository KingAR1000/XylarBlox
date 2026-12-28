use super::cards::{Card, card, grid};
use super::section::Section;
use super::{UNITS, column, scrolling, search_entry, tab_strip};
use crate::backend::roblox_web;
use crate::backend::roblox_web::people::{self, Change};
use crate::components::custom_ui::person_details::{action, friendship_button, show_details};
use crate::components::custom_ui::remote_picture::remote_picture;
use crate::components::custom_ui::sign_in_prompt::sign_in_prompt;
use crate::components::custom_ui::{follow_while_alive, label, message, say};
use crate::localization::{tr, translatable};
use crate::state::{AppState, Friendship, Person};
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

const TABS: [&str; 3] = [
    translatable("Friends"),
    translatable("Requests"),
    translatable("Find people"),
];
const MY_FRIENDS: usize = 0;
const REQUESTS: usize = 1;

pub fn friends(state: &AppState) -> gtk::Widget {
    let section = Section::new();
    let tab = Rc::new(std::cell::Cell::new(MY_FRIENDS));
    let searched = Rc::new(RefCell::new(String::new()));

    let search = search_entry(
        tr("Search by username"),
        glib::clone!(
            #[strong]
            state,
            #[strong]
            section,
            #[strong]
            searched,
            move |text| {
                searched.replace(text.to_owned());
                find_people(&section, &state, text);
            }
        ),
    );
    search.set_visible(false);

    let content = column();
    content.append(&tab_strip(
        &TABS.map(tr),
        glib::clone!(
            #[strong]
            state,
            #[strong]
            section,
            #[strong]
            tab,
            #[weak]
            search,
            move |position| {
                tab.set(position);
                show_tab(&section, &state, position, &search, &searched.borrow());
            }
        ),
    ));
    content.append(&search);
    content.append(&scrolling(&section.content));
    follow_while_alive(
        &content,
        state,
        &["roblox-people"],
        glib::clone!(
            #[weak]
            search,
            move |_, state| {
                let is_finding_people = tab.get() > REQUESTS;
                if !is_finding_people || !state.roblox_people().is_loaded() {
                    show_tab(&section, state, tab.get(), &search, "");
                }
            }
        ),
    );
    content.upcast()
}

fn show_tab(
    section: &Section,
    state: &AppState,
    tab: usize,
    search: &gtk::SearchEntry,
    searched: &str,
) {
    let people = state.roblox_people();
    search.set_visible(tab > REQUESTS && people.is_loaded());
    if !people.is_loaded() {
        section.show(&sign_in_prompt(state));
        return;
    }
    match tab {
        MY_FRIENDS if people.friends.is_empty() => section.show(&message(tr("No friends yet."))),
        MY_FRIENDS => section.show(&grid(
            people
                .friends
                .iter()
                .map(|friend| friend_card(state, friend)),
        )),
        REQUESTS if people.requests.is_empty() => {
            section.show(&message(tr("No friend requests waiting.")));
        }
        REQUESTS => {
            let rows = column();
            for person in &people.requests {
                rows.append(&person_row(state, person));
            }
            section.show(&rows);
        }
        _ => {
            search.grab_focus();
            find_people(section, state, searched);
        }
    }
}

fn find_people(section: &Section, state: &AppState, text: &str) {
    let Some(session) = roblox_web::session(state) else {
        return;
    };
    if text.chars().count() < 3 {
        section.show(&message(tr("Type at least three letters of a username.")));
        return;
    }
    let my_id = state.roblox_people().me.id;
    let text = text.to_owned();
    let state = state.clone();
    section.fill(
        move || people::search(&session, my_id, &text),
        move |content, found| {
            if found.is_empty() {
                content.append(&message(tr("Nobody found.")));
            }
            for person in &found {
                content.append(&person_row(&state, person));
            }
        },
    );
}

fn friend_card(state: &AppState, friend: &Person) -> Card {
    let card = card(
        state,
        &friend.avatar_url,
        &friend.display_name,
        Some(friend.presence.label()),
    );
    let friend = friend.clone();
    card.button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| show_details(button, &state, &friend)
    ));
    card
}

fn person_row(state: &AppState, person: &Person) -> gtk::Box {
    let words = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .build();
    words.append(&label(&person.display_name, "row-title"));
    words.append(&label(&format!("@{}", person.name), "row-detail"));

    let row = gtk::Box::builder().css_classes(["row"]).build();
    row.append(&remote_picture(
        &person.headshot_url,
        UNITS.px(28.0),
        UNITS.px(28.0),
        "circle",
    ));
    row.append(&words);
    if person.friendship == Friendship::RequestReceived {
        row.append(&decline_button(state, person.id));
    }
    row.append(&friendship_button(state, person, UNITS.px(9.0)));
    row
}

fn decline_button(state: &AppState, person_id: u64) -> gtk::Button {
    let decline = action(tr("Decline"));
    decline.add_css_class("quiet");
    decline.set_valign(gtk::Align::Center);
    decline.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            let Some(session) = roblox_web::session(&state) else {
                return;
            };
            button.set_sensitive(false);
            let button = button.clone();
            let state = state.clone();
            roblox_web::ask(
                move || people::change(&session, person_id, Change::Decline),
                move |declined| {
                    button.set_sensitive(true);
                    match declined {
                        Ok(()) => roblox_web::refresh_people(&state),
                        Err(error) => say(&button, &format!("{error:#}")),
                    }
                },
            );
        }
    ));
    decline
}
