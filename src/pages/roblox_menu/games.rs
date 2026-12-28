use super::cards::{Card, card, grid};
use super::section::Section;
use super::sidebar::with_thousands;
use super::{column, scrolling, search_entry};
use crate::backend;
use crate::backend::roblox_web::experiences::{self, Experience, Sort};
use crate::components::custom_ui::{can_join, follow_while_alive, label, message, say};
use crate::localization::{tr, tr_format};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const PROPERTIES_THAT_DECIDE_JOINING: [&str; 3] = ["can-play", "busy", "running"];

pub fn games(state: &AppState) -> gtk::Widget {
    let section = Section::new();
    show_popular(&section, state);
    let search = search_entry(
        tr("Search games"),
        glib::clone!(
            #[strong]
            state,
            #[strong]
            section,
            move |text| {
                if text.is_empty() {
                    show_popular(&section, &state);
                    return;
                }
                let text = text.to_owned();
                let state = state.clone();
                section.fill(
                    move || experiences::search(&text),
                    move |content, found| {
                        if found.is_empty() {
                            content.append(&message(tr("No games found.")));
                        } else {
                            content.append(&grid(found.iter().map(|game| game_card(&state, game))));
                        }
                    },
                );
            }
        ),
    );
    let content = column();
    content.append(&search);
    content.append(&scrolling(&section.content));
    content.upcast()
}

fn show_popular(section: &Section, state: &AppState) {
    let state = state.clone();
    section.fill(experiences::popular, move |content, sorts| {
        show_sorts(content, &state, &sorts);
    });
}

pub fn show_sorts(content: &gtk::Box, state: &AppState, sorts: &[Sort]) {
    for sort in sorts {
        content.append(&label(&sort.title, "section-title"));
        content.append(&grid(
            sort.experiences.iter().map(|game| game_card(state, game)),
        ));
    }
}

fn game_card(state: &AppState, game: &Experience) -> Card {
    let players = game
        .player_count
        .map(|count| tr_format!("{players} playing", players = with_thousands(count)));
    let card = card(state, &game.icon_url, &game.name, players.as_deref());
    joins_game(&card.button, state, game.place_id);
    card
}

pub fn joins_game(button: &gtk::Button, state: &AppState, place_id: u64) {
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            say(button, tr("Starting the game…"));
            backend::join_game(&state, place_id);
        }
    ));
    sensitive_when_joinable(button, state);
}

pub fn sensitive_when_joinable(button: &gtk::Button, state: &AppState) {
    follow_while_alive(
        button,
        state,
        &PROPERTIES_THAT_DECIDE_JOINING,
        |button, state| button.set_sensitive(can_join(state)),
    );
}
