use crate::backend;
use crate::backend::roblox_web::{self, experiences};
use crate::components::custom_ui::remote_picture::{RemotePicture, remote_picture};
use crate::components::custom_ui::{can_join, clear, follow_while_alive};
use crate::localization::{tr, tr_format};
use crate::pages::servers::place_link::{JoinTarget, join_target_in};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

const WIDTH: i32 = 340;
const PICTURE_SIZE: i32 = 36;
const MOST_SHOWN: usize = 5;
const TYPING_PAUSE_MS: u32 = 450;
const SHORTEST_SEARCH: usize = 2;
const INVALID_INPUT_STYLE: &str = "error";

struct Suggestion {
    place_id: u64,
    name: String,
    detail: Option<String>,
    icon_url: String,
}

#[derive(Clone)]
struct JoinBox {
    state: AppState,
    entry: gtk::SearchEntry,
    suggestions: gtk::Box,
    popover: gtk::Popover,
    latest_question: Rc<Cell<u64>>,
    is_in_use: Rc<Cell<bool>>,
}

pub fn join_box(state: &AppState) -> gtk::Widget {
    let entry = gtk::SearchEntry::builder()
        .placeholder_text(tr("Search a game or paste a link"))
        .search_delay(TYPING_PAUSE_MS)
        .width_request(WIDTH)
        .halign(gtk::Align::Center)
        .margin_top(12)
        .build();
    let suggestions = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .width_request(WIDTH)
        .build();
    let popover = gtk::Popover::builder()
        .child(&suggestions)
        .autohide(false)
        .has_arrow(false)
        .position(gtk::PositionType::Bottom)
        .build();
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    content.append(&entry);
    popover.set_parent(&content);
    content.connect_destroy(glib::clone!(
        #[weak]
        popover,
        move |_| popover.unparent()
    ));

    let join_box = JoinBox {
        state: state.clone(),
        entry: entry.clone(),
        suggestions,
        popover: popover.clone(),
        latest_question: Rc::default(),
        is_in_use: Rc::default(),
    };
    entry.connect_search_changed(glib::clone!(
        #[strong]
        join_box,
        move |_| join_box.suggest()
    ));
    entry.connect_activate(glib::clone!(
        #[strong]
        join_box,
        move |_| join_box.join_what_is_typed()
    ));
    entry.connect_stop_search(glib::clone!(
        #[strong]
        join_box,
        move |_| join_box.close()
    ));

    let focus = gtk::EventControllerFocus::new();
    focus.connect_enter(glib::clone!(
        #[strong]
        join_box,
        move |_| {
            join_box.is_in_use.set(true);
            join_box.suggest();
        }
    ));
    focus.connect_leave(move |_| {
        join_box.is_in_use.set(false);
        join_box.close();
    });
    content.add_controller(focus);

    follow_while_alive(
        &content,
        state,
        &["can-play", "busy", "running"],
        |content, state| content.set_sensitive(can_join(state)),
    );
    content.upcast()
}

impl JoinBox {
    fn suggest(&self) {
        self.entry.remove_css_class(INVALID_INPUT_STYLE);
        let question = self.latest_question.get() + 1;
        self.latest_question.set(question);
        let text = self.entry.text().trim().to_owned();
        if !self.is_in_use.get() {
            return;
        }
        if text.is_empty() {
            self.show_recent_games(question);
        } else if is_a_link(&text) || text.chars().count() < SHORTEST_SEARCH {
            self.popover.popdown();
        } else {
            self.search(question, text);
        }
    }

    fn search(&self, question: u64, text: String) {
        let join_box = self.clone();
        roblox_web::ask(
            move || experiences::search(&text),
            move |found| {
                if !join_box.still_wants(question) {
                    return;
                }
                match found {
                    Ok(games) if games.is_empty() => join_box.say(tr("No games found.")),
                    Ok(games) => {
                        join_box.show(games.into_iter().take(MOST_SHOWN).map(|game| {
                            Suggestion {
                                place_id: game.place_id,
                                name: game.name,
                                detail: game
                                    .player_count
                                    .map(|count| tr_format!("{players} playing", players = count)),
                                icon_url: game.icon_url,
                            }
                        }));
                    }
                    Err(error) => {
                        eprintln!("Couldn't search for games: {error:#}");
                        join_box.say(tr("Roblox didn't answer. Check your connection."));
                    }
                }
            },
        );
    }

    fn show_recent_games(&self, question: u64) {
        let history = self.state.server_history();
        let recent: Vec<Suggestion> = history
            .pinned_first()
            .take(MOST_SHOWN)
            .map(|game| Suggestion {
                place_id: game.place_id,
                name: game.title(),
                detail: Some(tr("Jump back in").to_owned()),
                icon_url: String::new(),
            })
            .collect();
        if recent.is_empty() {
            self.popover.popdown();
            return;
        }
        let place_ids: Vec<u64> = recent.iter().map(|game| game.place_id).collect();
        let pictures = self.show(recent.into_iter());
        let join_box = self.clone();
        roblox_web::ask(
            move || experiences::icons_of_places(&place_ids),
            move |icons| {
                if !join_box.still_wants(question) {
                    return;
                }
                for (place_id, url) in icons.unwrap_or_default() {
                    if let Some(picture) = pictures.get(&place_id) {
                        picture.show(&url);
                    }
                }
            },
        );
    }

    fn show(&self, suggestions: impl Iterator<Item = Suggestion>) -> HashMap<u64, RemotePicture> {
        clear(&self.suggestions);
        let pictures = suggestions
            .map(|suggestion| {
                let picture = remote_picture(
                    &suggestion.icon_url,
                    PICTURE_SIZE,
                    PICTURE_SIZE,
                    "join-picture",
                );
                self.suggestions.append(&self.button(&suggestion, &picture));
                (suggestion.place_id, picture)
            })
            .collect();
        self.popover.popup();
        pictures
    }

    fn button(&self, suggestion: &Suggestion, picture: &RemotePicture) -> gtk::Button {
        let texts = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .build();
        texts.append(&line(&suggestion.name, &[]));
        if let Some(detail) = &suggestion.detail {
            texts.append(&line(detail, &["dim-label", "caption"]));
        }
        let content = gtk::Box::builder().spacing(10).build();
        content.append(picture);
        content.append(&texts);
        let button = gtk::Button::builder()
            .child(&content)
            .css_classes(["flat"])
            .focus_on_click(false)
            .build();
        let place_id = suggestion.place_id;
        button.connect_clicked(glib::clone!(
            #[strong(rename_to = join_box)]
            self,
            move |_| join_box.join(JoinTarget::Game(place_id))
        ));
        button
    }

    fn say(&self, text: &str) {
        clear(&self.suggestions);
        self.suggestions.append(
            &gtk::Label::builder()
                .label(text)
                .css_classes(["dim-label"])
                .margin_top(8)
                .margin_bottom(8)
                .build(),
        );
        self.popover.popup();
    }

    fn join_what_is_typed(&self) {
        let text = self.entry.text();
        match join_target_in(&text) {
            Some(target) => self.join(target),
            None if is_a_link(&text) => {
                self.entry.add_css_class(INVALID_INPUT_STYLE);
                self.say(tr("Roblox can't open this link."));
            }
            None => self.suggest(),
        }
    }

    fn join(&self, target: JoinTarget) {
        self.entry.set_text("");
        self.close();
        match target {
            JoinTarget::Game(place_id) => backend::join_game(&self.state, place_id),
            JoinTarget::Link(link) => backend::open_link(&self.state, link),
        }
    }

    fn close(&self) {
        self.latest_question.set(self.latest_question.get() + 1);
        self.popover.popdown();
    }

    fn still_wants(&self, question: u64) -> bool {
        self.latest_question.get() == question
    }
}

fn line(text: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .css_classes(classes.to_vec())
        .xalign(0.0)
        .hexpand(true)
        .max_width_chars(1)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build()
}

fn is_a_link(text: &str) -> bool {
    text.contains('/') || text.contains("roblox.com") || text.contains("placeId=")
}

#[cfg(test)]
mod tests {
    use super::is_a_link;

    #[test]
    fn links_and_private_codes_are_never_searched() {
        for link in [
            "https://www.roblox.com/share?code=abc&type=Server",
            "roblox.com/games/1818",
            "roblox://placeId=1818&linkCode=secret",
            "placeId=1818&linkCode=secret",
        ] {
            assert!(is_a_link(link), "{link}");
        }
        assert!(!is_a_link("natural disaster"));
    }
}
