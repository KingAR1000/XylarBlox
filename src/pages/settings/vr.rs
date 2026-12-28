use super::bound_rows::{choice_row, number_row, switch_row};
use super::vr_access::ask_for_vr_access_when_turned_on;
use crate::localization::tr;
use crate::state::{AppState, VR_RENDER_SCALE_RANGE, VrRefreshRate};
use adw::prelude::*;

const RENDER_SCALE_STEP: u32 = 5;

pub fn vr_section(state: &AppState) -> gtk::Box {
    let vr_row = switch_row(state, "vr", tr("Play in VR"));
    state
        .bind_property("vr-status", &vr_row, "subtitle")
        .sync_create()
        .build();
    vr_row.set_use_markup(false);
    ask_for_vr_access_when_turned_on(&vr_row);

    let mirror_row = switch_row(state, "vr-mirror", tr("Show the game in its window too"));
    mirror_row.set_subtitle(tr(
        "Copies the headset's picture about 30 times a second. Turn it off for the smoothest VR",
    ));

    let refresh_rate_row =
        choice_row::<VrRefreshRate>(state, "vr-refresh-rate", tr("Headset refresh rate"));
    refresh_rate_row.set_subtitle(tr(
        "A lower rate your PC can hold feels smoother than a higher one it misses",
    ));

    let zink_row = switch_row(state, "vr-zink", tr("OpenGL on Vulkan (zink)"));
    zink_row.set_subtitle(tr("Runs Roblox's OpenGL renderer on Mesa's Vulkan driver"));

    let group = adw::PreferencesGroup::builder()
        .title("VR")
        .description(tr(
            "Plays Roblox on a headset through this computer's OpenXR runtime, \
             like SteamVR, WiVRn or Monado. VR uses Roblox's OpenGL renderer.",
        ))
        .build();
    group.add(&vr_row);
    for row in [
        mirror_row.upcast::<gtk::Widget>(),
        render_scale_row(state).upcast(),
        refresh_rate_row.upcast(),
        zink_row.upcast(),
    ] {
        state
            .bind_property("vr", &row, "sensitive")
            .sync_create()
            .build();
        group.add(&row);
    }

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);

    section
}

fn render_scale_row(state: &AppState) -> adw::SpinRow {
    let row = number_row(
        state,
        "vr-render-scale",
        tr("Render scale (%)"),
        VR_RENDER_SCALE_RANGE,
        RENDER_SCALE_STEP,
    );
    row.set_subtitle(tr(
        "Percent of the headset's recommended resolution. The setting that changes FPS the most",
    ));
    row
}
