use super::bound_rows::switch_row;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

#[cfg(target_os = "linux")]
const BOOST_SUBTITLE: &str = "Keeps more compiled shaders. With a separate graphics card and six or more cores, also holds the fastest power profile and keeps Roblox's threads ready between frames";
#[cfg(not(target_os = "linux"))]
const BOOST_SUBTITLE: &str = "Runs Roblox on the fastest graphics card, unless you already chose one, and stops Windows from slowing it down to save power";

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

    #[cfg(not(target_os = "macos"))]
    {
        let low_end_pc_row = switch_row(state, "low-end-pc", "Low-end PC");
        low_end_pc_row.set_subtitle(
            "For laptops with little memory or built-in graphics: the lowest quality, a plain sky, no shadows and less memory used",
        );
        only_one_active(&ultra_performance_row, &low_end_pc_row);
        group.add(&low_end_pc_row);
    }

    group
}

fn only_one_active(first: &adw::SwitchRow, second: &adw::SwitchRow) {
    for (changed, other) in [(first, second), (second, first)] {
        changed.connect_active_notify(glib::clone!(
            #[weak]
            other,
            move |changed| {
                if changed.is_active() {
                    other.set_active(false);
                }
            }
        ));
    }
}
