use super::bound_rows::{number_row, switch_row};
use crate::localization::tr;
use crate::state::AppState;
use adw::prelude::*;

pub fn session_group(state: &AppState) -> adw::PreferencesGroup {
    let hide_row = switch_row(
        state,
        "hide-launcher-while-playing",
        tr("Get out of the way"),
    );
    hide_row.set_subtitle(tr(
        "The window closes when Roblox opens, and XylarBlox ends with the game",
    ));

    let reopen_row = switch_row(state, "open-after-exit", tr("Come back after the game"));
    let playtime_row = switch_row(state, "show-playtime", tr("Playtime counter"));
    playtime_row.set_subtitle(tr("Your total time in Roblox, on the home page"));

    let location_row = switch_row(
        state,
        "notify-server-location",
        tr("Tell me where the server is"),
    );
    location_row.set_subtitle(
        tr("A notification with the server's city. ipinfo.io receives the server's address and sees yours too"),
    );

    let group = adw::PreferencesGroup::builder()
        .title(tr("During the game"))
        .build();
    group.add(&hide_row);
    group.add(&reopen_row);
    group.add(&playtime_row);
    group.add(&location_row);
    group.add(&cpu_core_limit_row(state));
    #[cfg(target_os = "linux")]
    group.add(&video_memory_row(state));
    group
}

fn cpu_core_limit_row(state: &AppState) -> adw::SpinRow {
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u32);
    let row = number_row(state, "cpu-core-limit", tr("CPU core limit"), 0..=cores, 1);
    row.set_subtitle(tr("Experimental. 0 means no limit"));
    row
}

#[cfg(target_os = "linux")]
const MAX_VIDEO_MEMORY_MB: u32 = 65536;
#[cfg(target_os = "linux")]
const VIDEO_MEMORY_STEP_MB: u32 = 256;

#[cfg(target_os = "linux")]
fn video_memory_row(state: &AppState) -> adw::SpinRow {
    let row = number_row(
        state,
        "video-memory-mb",
        tr("Video memory (MB)"),
        0..=MAX_VIDEO_MEMORY_MB,
        VIDEO_MEMORY_STEP_MB,
    );
    row.set_subtitle(tr(
        "0 is automatic. A higher number can sharpen blurry textures on integrated graphics",
    ));
    row
}
