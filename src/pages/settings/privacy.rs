use super::bound_rows::switch_row;
use crate::state::AppState;
use adw::prelude::*;

pub fn privacy_group(state: &AppState) -> adw::PreferencesGroup {
    let telemetry_row = switch_row(state, "block-telemetry", "Stop telemetry");
    telemetry_row
        .set_subtitle("Cuts off Roblox's tracking and crash-report servers from the next launch");

    let group = adw::PreferencesGroup::builder().title("Privacy").build();
    group.add(&telemetry_row);
    group
}
