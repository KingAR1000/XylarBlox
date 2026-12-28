use super::bound_rows::{choice_row, switch_row};
use crate::localization::tr;
use crate::state::{AppState, GraphicsApi, ProcessPriority};
use adw::prelude::*;

pub fn windows_performance_rows(state: &AppState) -> [gtk::Widget; 5] {
    let api_row = choice_row::<GraphicsApi>(state, "graphics-api", tr("Graphics API"));
    api_row.set_subtitle(tr(
        "Automatic suits most computers. If Roblox stutters, try Vulkan and compare",
    ));

    let plan_row = switch_row(
        state,
        "fastest-power-plan",
        tr("High performance while playing"),
    );
    plan_row.set_subtitle(
        tr("Switches Windows to its High performance power plan and back afterwards. Uses more battery and makes more heat"),
    );

    let priority_row = choice_row::<ProcessPriority>(state, "process-priority", tr("Priority"));
    priority_row.set_subtitle(tr(
        "Helps when other programs are busy. High can make voice calls and recordings stutter",
    ));

    let background_row = switch_row(
        state,
        "save-power-in-background",
        tr("Slow down in the background"),
    );
    background_row.set_subtitle(tr(
        "Roblox gives way to other programs while you're in another window",
    ));

    let compression_row = switch_row(state, "compress-roblox", tr("Compress Roblox's files"));
    compression_row.set_subtitle(
        tr("Takes less space on the disk with the compression built into Windows. Turning it off undoes it"),
    );

    [
        api_row.upcast(),
        plan_row.upcast(),
        priority_row.upcast(),
        background_row.upcast(),
        compression_row.upcast(),
    ]
}
