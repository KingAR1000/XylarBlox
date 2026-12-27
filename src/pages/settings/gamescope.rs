use super::bound_rows::{choice_row, switch_row};
use crate::backend;
use crate::state::{AppState, GameResolution, Upscaler};
use adw::prelude::*;
use gtk::glib;

const PURPOSE: &str = "Runs Roblox in its own small display, so it can draw fewer pixels and fill the screen anyway. Not used for Studio or VR";
const MISSING: &str = "Needs the gamescope package, which isn't installed";

pub fn gamescope_group(state: &AppState) -> adw::PreferencesGroup {
    let switch = switch_row(state, "gamescope", "Play inside Gamescope");
    if backend::gamescope_is_installed() {
        switch.set_subtitle(PURPOSE);
    } else {
        switch.set_subtitle(MISSING);
        switch.set_sensitive(state.gamescope());
    }

    let resolution_row =
        choice_row::<GameResolution>(state, "gamescope-resolution", "Roblox's resolution");
    resolution_row.set_subtitle("Lower is faster when the graphics card is the limit");

    let upscaler_row = choice_row::<Upscaler>(state, "gamescope-upscaler", "Enlarge with");
    let fullscreen_row = switch_row(state, "gamescope-fullscreen", "Start in full screen");
    fullscreen_row.set_subtitle("Super+F switches while playing, unless your desktop uses it");

    let group = adw::PreferencesGroup::builder()
        .title("Gamescope")
        .description("Changes apply the next time Roblox starts.")
        .build();
    group.add(&switch);
    group.add(&resolution_row);
    group.add(&upscaler_row);
    group.add(&fullscreen_row);

    state.follow_properties(
        &["gamescope", "gamescope-resolution"],
        glib::clone!(
            #[weak]
            resolution_row,
            #[weak]
            upscaler_row,
            #[weak]
            fullscreen_row,
            move |state| {
                resolution_row.set_visible(state.gamescope());
                fullscreen_row.set_visible(state.gamescope());
                upscaler_row.set_visible(
                    state.gamescope() && state.gamescope_resolution() != GameResolution::Full,
                );
            }
        ),
    );
    group
}
