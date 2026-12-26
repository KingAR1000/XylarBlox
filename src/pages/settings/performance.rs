use super::bound_rows::switch_row;
use crate::state::AppState;
use adw::prelude::*;

#[cfg(target_os = "linux")]
const BOOST_SUBTITLE: &str = "Holds your PC's fastest power profile while you play, keeps Roblox's threads ready between frames and keeps more compiled shaders. Turn it off to save battery";
#[cfg(not(target_os = "linux"))]
const BOOST_SUBTITLE: &str =
    "Asks Windows to run Roblox on the fastest graphics card, unless you already chose one";

pub fn performance_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("Performance")
        .description("Changes apply the next time Roblox starts.")
        .build();

    let boost_row = switch_row(state, "performance-boost", "Performance boost");
    boost_row.set_subtitle(BOOST_SUBTITLE);
    group.add(&boost_row);

    let ultra_performance_row = switch_row(state, "ultra-performance", "Ultra Performance");
    ultra_performance_row.set_subtitle(
        "Simpler graphics that keep lights and shadows: low textures, simpler shapes, no grass and no antialiasing. Overrides conflicting FastFlags",
    );
    group.add(&ultra_performance_row);

    group
}
