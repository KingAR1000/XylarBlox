use super::bound_rows::switch_row;
#[cfg(target_os = "linux")]
use crate::backend::{self, BoostEffect};
use crate::localization::tr;
#[cfg(not(target_os = "linux"))]
use crate::localization::translatable;
use crate::state::AppState;
use adw::prelude::*;
#[cfg(target_os = "linux")]
use gtk::glib;

#[cfg(not(target_os = "linux"))]
const BOOST_SUBTITLE: &str = translatable(
    "Runs Roblox on the fastest graphics card, unless you already chose one, and stops Windows from slowing it down to save power",
);

pub fn performance_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Performance"))
        .description(tr("Changes apply the next time Roblox starts."))
        .build();

    let boost_row = switch_row(state, "performance-boost", tr("Performance boost"));
    #[cfg(not(target_os = "linux"))]
    boost_row.set_subtitle(tr(BOOST_SUBTITLE));
    #[cfg(target_os = "linux")]
    state.follow_properties(
        &["gpu", "available-gpus", "cpu-core-limit", "runtime"],
        glib::clone!(
            #[weak]
            boost_row,
            move |state| boost_row.set_subtitle(what_the_boost_does(state))
        ),
    );
    group.add(&boost_row);

    group
}

#[cfg(target_os = "linux")]
fn what_the_boost_does(state: &AppState) -> &'static str {
    match backend::boost_effect(state) {
        BoostEffect::SeparateCardAndProcessor => tr(
            "Runs Roblox on your separate graphics card, holds the fastest power profile and keeps Roblox's threads ready between frames",
        ),
        BoostEffect::SeparateCard => {
            tr("Runs Roblox on your separate graphics card and remembers more compiled shaders")
        }
        BoostEffect::ShaderCacheOnly => tr(
            "Remembers more compiled shaders, so games you know stutter less. On built-in graphics don't expect more FPS",
        ),
    }
}
