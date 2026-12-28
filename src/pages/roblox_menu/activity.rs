use super::games::{joins_game, sensitive_when_joinable};
use super::{column, scrolling};
use crate::backend;
use crate::components::custom_ui::person_details::action;
use crate::components::custom_ui::{clear, follow_while_alive, label, message, say};
use crate::localization::{tr, tr_format};
use crate::pages::servers::time_since::time_since;
use crate::state::{AppState, PlayedGame};
use crate::utils::format_playtime;
use adw::prelude::*;
use gtk::glib;

pub fn activity(state: &AppState) -> gtk::Widget {
    let content = column();
    follow_while_alive(
        &content,
        state,
        &["server-history", "playtime-seconds"],
        |content, state| {
            clear(content);
            content.append(&label(
                &tr_format!(
                    "Played for {time}",
                    time = format_playtime(state.playtime_seconds())
                ),
                "section-title",
            ));
            let history = state.server_history();
            if history.0.is_empty() {
                content.append(&message(tr("Games you play show up here.")));
            }
            for game in &history.0 {
                content.append(&game_row(state, game));
            }
        },
    );
    scrolling(&content).upcast()
}

fn game_row(state: &AppState, game: &PlayedGame) -> gtk::Box {
    let name = if game.name.is_empty() {
        tr_format!("Place {number}", number = game.place_id)
    } else {
        game.name.clone()
    };
    let words = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .build();
    words.append(&label(&name, "row-title"));
    let row = gtk::Box::builder().css_classes(["row"]).build();
    row.append(&words);

    if let Some(server) = game.servers.first() {
        let place = server.location.as_deref().unwrap_or(tr("Location unknown"));
        words.append(&label(
            &format!("{} · {place}", time_since(server.joined_at)),
            "row-detail",
        ));
        let rejoin = action(tr("Same server"));
        rejoin.add_css_class("quiet");
        let (place_id, job_id) = (game.place_id, server.job_id.clone());
        rejoin.connect_clicked(glib::clone!(
            #[strong]
            state,
            move |button| {
                say(button, tr("Going back to that server…"));
                backend::rejoin_server(&state, place_id, &job_id);
            }
        ));
        sensitive_when_joinable(&rejoin, state);
        row.append(&rejoin);
    }
    let play = action(tr("Play"));
    joins_game(&play, state, game.place_id);
    row.append(&play);
    let mut child = row.first_child();
    while let Some(current) = child {
        current.set_valign(gtk::Align::Center);
        child = current.next_sibling();
    }
    row
}
