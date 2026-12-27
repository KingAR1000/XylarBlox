use super::bound_rows::{show_when, switch_row};
#[cfg(target_os = "linux")]
use super::discord_access::ask_for_discord_access_when_turned_on;
use crate::state::AppState;
use adw::prelude::*;

pub fn discord_group(state: &AppState) -> adw::PreferencesGroup {
    let share = switch_row(state, "discord-rich-presence", "Show XylarBlox on Discord");
    share.set_subtitle("Off unless you turn it on. Needs the Discord app, not the website");
    #[cfg(target_os = "linux")]
    ask_for_discord_access_when_turned_on(&share);

    let group = adw::PreferencesGroup::builder().title("Discord").build();
    group.add(&share);
    for (property, title, subtitle) in [
        (
            "discord-shows-game",
            "Game you're playing",
            "Its name, creator and picture. Off shows only \"Playing Roblox\"",
        ),
        (
            "discord-shows-playtime",
            "Hours played",
            "Your total time in Roblox through XylarBlox",
        ),
        (
            "discord-shows-game-link",
            "Link to the game",
            "A button that opens the game's page on Roblox",
        ),
    ] {
        let row = switch_row(state, property, title);
        row.set_subtitle(subtitle);
        show_when(&row, state, "discord-rich-presence", |is_on: bool| is_on);
        if property == "discord-shows-game-link" {
            state
                .bind_property("discord-shows-game", &row, "sensitive")
                .sync_create()
                .build();
        }
        group.add(&row);
    }
    group
}
