use super::bound_rows::{choice_row, switch_row};
use crate::state::{AppState, ProcessPriority};
use adw::prelude::*;

pub fn windows_performance_rows(state: &AppState) -> [gtk::Widget; 3] {
    let priority_row = choice_row::<ProcessPriority>(state, "process-priority", "Priority");
    priority_row.set_subtitle(
        "How much Windows favors Roblox over other programs. High can make voice calls and recordings stutter",
    );

    let background_row = switch_row(
        state,
        "save-power-in-background",
        "Slow down in the background",
    );
    background_row
        .set_subtitle("Roblox gives way to other programs while you're in another window");

    let compression_row = switch_row(state, "compress-roblox", "Compress Roblox's files");
    compression_row.set_subtitle(
        "Takes less space on the disk with the compression built into Windows. Turning it off undoes it",
    );

    [
        priority_row.upcast(),
        background_row.upcast(),
        compression_row.upcast(),
    ]
}
