use crate::localization::tr;
use crate::state::{AppState, RobloxSetting, RobloxSettings, SettingValue};
use gtk::{gio, glib};
use std::cell::Cell;
use std::path::PathBuf;

thread_local! {
    static SETTINGS_REVISION: Cell<u64> = const { Cell::new(0) };
}

fn next_settings_revision() -> u64 {
    SETTINGS_REVISION.with(|revision| {
        let next = revision.get().wrapping_add(1);
        revision.set(next);
        next
    })
}

fn load_settings() -> (RobloxSettings, bool) {
    let path = settings_path();
    let installed = path.is_some();
    (
        path.map_or(RobloxSettings::NotCreated, |p| {
            crate::settings_file::load(&p)
        }),
        installed,
    )
}

fn apply_settings(state: &AppState, revision: u64, settings: RobloxSettings, installed: bool) {
    if SETTINGS_REVISION.get() != revision {
        return;
    }
    if state.roblox_settings() != settings {
        state.set_roblox_settings(settings);
    }
    if cfg!(target_os = "macos") && state.roblox_installed() != installed {
        state.set_roblox_installed(installed);
    }
}

fn settings_path() -> Option<PathBuf> {
    crate::settings_file::newest_in(&super::roblox_data_directory()?)
}

pub fn reload_roblox_settings(state: &AppState) {
    if state.busy() {
        return;
    }
    let revision = next_settings_revision();
    let state = state.clone();
    glib::spawn_future_local(async move {
        match gio::spawn_blocking(load_settings).await {
            Ok((settings, installed)) => apply_settings(&state, revision, settings, installed),
            Err(_) => state.append_log("Settings reader stopped unexpectedly\n"),
        }
    });
}

pub fn change_roblox_setting(state: &AppState, setting: RobloxSetting, value: SettingValue) {
    if state.busy() {
        return;
    }
    state.set_busy(true);
    let revision = next_settings_revision();
    let state = state.clone();
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(move || -> anyhow::Result<RobloxSettings> {
            super::ensure_player_closed()?;
            let file = settings_path()
                .ok_or_else(|| anyhow::anyhow!("Open Player once to create its settings"))?;
            crate::settings_file::save(&file, setting, value)?;
            Ok(crate::settings_file::load(&file))
        })
        .await;
        state.set_busy(false);
        match result {
            Ok(Ok(settings)) => {
                apply_settings(&state, revision, settings, true);
                if SETTINGS_REVISION.get() != revision {
                    reload_roblox_settings(&state);
                }
            }
            Ok(Err(error)) => {
                reload_roblox_settings(&state);
                state.report_error(&format!("{error:#}"));
            }
            Err(_) => {
                reload_roblox_settings(&state);
                state.report_error(tr("Settings worker stopped unexpectedly"));
            }
        }
    });
}
