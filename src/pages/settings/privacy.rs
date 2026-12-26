use super::account::account_group;
use super::bound_rows::switch_row;
use crate::backend;
use crate::state::{AppState, XYLARBLOX_PREFIX};
use adw::prelude::*;

const FILES_ARE_HIDDEN: &str = "Roblox normally sees your whole disk. This leaves it only its own folders, so uploads from your PC won't find your files. Not used for Studio or VR";
const FILES_CANNOT_BE_HIDDEN: &str =
    "Needs Bubblewrap (the bubblewrap package), which isn't working on this system";

pub fn privacy_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&protection_group(state));
    section.append(&tracking_group(state));
    section.append(&leftovers_group(state));
    section.append(&account_group(state));
    section
}

fn protection_group(state: &AppState) -> adw::PreferencesGroup {
    let isolation_row = switch_row(state, "isolate-files", "Hide my files from Roblox");
    if backend::file_isolation_is_available() {
        isolation_row.set_subtitle(FILES_ARE_HIDDEN);
    } else {
        isolation_row.set_subtitle(FILES_CANNOT_BE_HIDDEN);
        isolation_row.set_sensitive(state.isolate_files());
    }

    let folders_row = switch_row(state, "lock-data-folders", "Lock XylarBlox's folders");
    folders_row
        .set_subtitle("Other accounts on this computer can't read your saved Roblox session");

    let links_row = switch_row(state, "confirm-links", "Ask before opening links");
    links_row.set_subtitle("Websites can't start Roblox or Studio without your OK");

    let group = adw::PreferencesGroup::builder()
        .title("Protection")
        .description("Everything here is optional.")
        .build();
    group.add(&isolation_row);
    group.add(&folders_row);
    group.add(&links_row);
    group
}

fn tracking_group(state: &AppState) -> adw::PreferencesGroup {
    let telemetry_row = switch_row(state, "block-telemetry", "Stop telemetry");
    telemetry_row
        .set_subtitle("Cuts off Roblox's tracking and crash-report servers from the next launch");

    let group = adw::PreferencesGroup::builder().title("Tracking").build();
    group.add(&telemetry_row);
    group
}

fn leftovers_group(state: &AppState) -> adw::PreferencesGroup {
    let history_row = switch_row(state, "skip-server-history", "Don't remember servers");
    history_row.set_subtitle(
        "New servers stay out of the Servers page. Forget all there erases the ones already saved",
    );

    let traces_row = switch_row(
        state,
        "clear-traces-after-playing",
        "Clean up after playing",
    );
    traces_row.set_subtitle(
        "Deletes Roblox's cache, logs and crash reports when it closes. The next launch downloads more",
    );

    let sign_out_row = switch_row(state, "sign-out-after-playing", "Sign out after playing");
    sign_out_row.set_subtitle("For shared computers. Roblox asks you to sign in every time");

    for row in [&traces_row, &sign_out_row] {
        state
            .bind_property("prefix", row, "sensitive")
            .transform_to(|_, prefix: String| Some(prefix == XYLARBLOX_PREFIX))
            .sync_create()
            .build();
    }

    let group = adw::PreferencesGroup::builder()
        .title("Left on this computer")
        .build();
    group.add(&history_row);
    group.add(&traces_row);
    group.add(&sign_out_row);
    group
}
