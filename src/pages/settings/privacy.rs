#[cfg(target_os = "linux")]
use super::account::account_group;
use super::bound_rows::switch_row;
#[cfg(target_os = "linux")]
use crate::backend;
use crate::state::AppState;
#[cfg(target_os = "linux")]
use crate::state::XYLARBLOX_PREFIX;
use adw::prelude::*;
#[cfg(target_os = "linux")]
use gtk::glib;

#[cfg(target_os = "linux")]
const FILES_ARE_HIDDEN: &str = "Roblox normally sees your whole disk. This leaves it only its own folders, so uploads from your PC won't find your files. Not used for Studio or VR";
#[cfg(target_os = "linux")]
const FILES_CANNOT_BE_HIDDEN: &str =
    "Needs Bubblewrap (the bubblewrap package), which isn't working on this system";

pub fn privacy_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&protection_group(state));
    #[cfg(target_os = "linux")]
    section.append(&senses_group(state));
    #[cfg(target_os = "linux")]
    section.append(&connections_group(state));
    section.append(&leftovers_group(state));
    #[cfg(target_os = "linux")]
    section.append(&account_group(state));
    section
}

#[cfg(target_os = "windows")]
fn protection_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Protection").build();
    group.add(&confirm_links_row(state));
    group
}

fn confirm_links_row(state: &AppState) -> adw::SwitchRow {
    let row = switch_row(state, "confirm-links", "Ask before opening links");
    row.set_subtitle(if cfg!(windows) {
        "Websites can't start Roblox or Studio without your OK. Works for the links XylarBlox handles, under Integration"
    } else {
        "Websites can't start Roblox or Studio without your OK"
    });
    row
}

#[cfg(target_os = "linux")]
fn protection_group(state: &AppState) -> adw::PreferencesGroup {
    let isolation_row = switch_row(state, "isolate-files", "Hide my files from Roblox");
    if backend::file_isolation_is_available() {
        isolation_row.set_subtitle(FILES_ARE_HIDDEN);
    } else {
        isolation_row.set_subtitle(FILES_CANNOT_BE_HIDDEN);
        isolation_row.set_sensitive(state.isolate_files());
    }

    let desktop_row = switch_row(state, "isolate-desktop", "Cut off desktop services");
    desktop_row.set_subtitle(
        "Also hides keyrings, SSH keys and other apps from Roblox. Links to your browser stop opening",
    );
    state
        .bind_property("isolate-files", &desktop_row, "sensitive")
        .sync_create()
        .build();

    let folders_row = switch_row(state, "lock-data-folders", "Lock XylarBlox's folders");
    folders_row
        .set_subtitle("Other accounts on this computer can't read your saved Roblox session");

    let encryption_row = switch_row(state, "encrypt-session", "Encrypt my saved sign-in");
    encryption_row.set_subtitle(
        "A copied file can't be used to get into your Roblox account. Your system keeps the key",
    );

    let dumps_row = switch_row(state, "forbid-core-dumps", "No memory dumps");
    dumps_row
        .set_subtitle("A Roblox crash can't save its memory, which holds your session, to disk");

    let group = adw::PreferencesGroup::builder()
        .title("Protection")
        .description("Everything here is optional.")
        .build();
    group.add(&recommended_row(state));
    group.add(&isolation_row);
    group.add(&desktop_row);
    group.add(&folders_row);
    group.add(&encryption_row);
    group.add(&dumps_row);
    group.add(&confirm_links_row(state));
    group
}

#[cfg(target_os = "linux")]
fn recommended_row(state: &AppState) -> adw::ButtonRow {
    let row = adw::ButtonRow::builder()
        .title("Turn on the recommended ones")
        .build();
    row.connect_activated(glib::clone!(
        #[strong]
        state,
        move |_| {
            if backend::file_isolation_is_available() {
                state.set_isolate_files(true);
            }
            state.set_lock_data_folders(true);
            state.set_forbid_core_dumps(true);
            state.set_confirm_links(true);
            state.set_block_telemetry(true);
        }
    ));
    row
}

#[cfg(target_os = "linux")]
fn blocked_hosts_row(state: &AppState) -> adw::EntryRow {
    let row = adw::EntryRow::builder()
        .title("Also block these addresses, separated by commas")
        .show_apply_button(true)
        .text(state.blocked_hosts())
        .build();
    row.connect_apply(glib::clone!(
        #[strong]
        state,
        move |row| {
            let hosts = backend::blockable_hosts_in(&row.text()).join(", ");
            row.set_text(&hosts);
            state.set_blocked_hosts(hosts);
        }
    ));
    row
}

#[cfg(target_os = "linux")]
fn senses_group(state: &AppState) -> adw::PreferencesGroup {
    let microphone_row = switch_row(state, "block-microphone", "Block my microphone");
    microphone_row.set_subtitle("Roblox is told this computer has no microphone");

    let notice_row = switch_row(state, "notify-microphone", "Tell me when the mic is on");
    notice_row.set_subtitle("Shows a notification for as long as Roblox is listening");
    state
        .bind_property("block-microphone", &notice_row, "sensitive")
        .invert_boolean()
        .sync_create()
        .build();

    let clipboard_row = switch_row(state, "private-clipboard", "Keep my clipboard private");
    clipboard_row.set_subtitle(
        "Roblox sees what you copied in other apps only when you press Ctrl+V. Not used for Studio",
    );

    let name_row = switch_row(state, "hide-computer-name", "Hide my computer's name");
    name_row.set_subtitle("Roblox is told it's called Mac");

    let group = adw::PreferencesGroup::builder()
        .title("What Roblox can see")
        .description("Changes apply the next time Roblox starts.")
        .build();
    group.add(&microphone_row);
    group.add(&notice_row);
    group.add(&clipboard_row);
    group.add(&name_row);
    group
}

#[cfg(target_os = "linux")]
fn refused_hosts_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title("Blocked this time").build();
    row.add_css_class("property");
    state.follow_properties(
        &["refused-hosts"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let hosts = state.refused_hosts();
                row.set_visible(!hosts.is_empty());
                row.set_subtitle(&hosts.join("\n"));
            }
        ),
    );
    row
}

#[cfg(target_os = "linux")]
fn connections_group(state: &AppState) -> adw::PreferencesGroup {
    let telemetry_row = switch_row(state, "block-telemetry", "Stop telemetry");
    telemetry_row.set_subtitle("Cuts off Roblox's tracking and crash-report servers");

    let voice_row = switch_row(state, "block-voice-chat", "Turn off voice chat");
    voice_row.set_subtitle(
        "Roblox can't reach its voice service, so your microphone isn't sent to other players",
    );

    let network_row = switch_row(
        state,
        "block-local-network",
        "Keep Roblox off my home network",
    );
    network_row.set_subtitle(
        "Games can't reach your router, printers or other devices. Playing over your own network stops working",
    );

    let vpn_row = switch_row(state, "require-vpn", "Only play with my VPN on");
    vpn_row.set_subtitle(
        "Roblox won't start without a WireGuard or OpenVPN connection, and closes if it drops",
    );

    let group = adw::PreferencesGroup::builder()
        .title("Connections")
        .description("Changes apply the next time Roblox starts.")
        .build();
    group.add(&telemetry_row);
    group.add(&voice_row);
    group.add(&network_row);
    group.add(&vpn_row);
    group.add(&blocked_hosts_row(state));
    group.add(&refused_hosts_row(state));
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

    let logs_row = switch_row(state, "clear-old-logs", "Delete old logs by itself");
    logs_row.set_subtitle("Roblox's logs disappear after 7 days");

    #[cfg(target_os = "linux")]
    let sign_out_row = {
        let row = switch_row(state, "sign-out-after-playing", "Sign out after playing");
        row.set_subtitle("For shared computers. Roblox asks you to sign in every time");
        row
    };
    #[cfg(target_os = "linux")]
    for row in [&traces_row, &logs_row, &sign_out_row] {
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
    group.add(&logs_row);
    #[cfg(target_os = "linux")]
    group.add(&sign_out_row);
    group
}
