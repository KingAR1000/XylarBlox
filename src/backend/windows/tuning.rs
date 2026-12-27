use super::background::run_quietly;
use super::performance::GraphicsPreset;
use super::{client_settings, compression, gpu_preference, roblox};
use crate::state::{AppState, Client, FastFlags};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

const PROPERTIES_THAT_DECIDE_FLAGS: [&str; 5] = [
    "fast-flags",
    "studio-fast-flags",
    "ultra-performance",
    "low-end-pc",
    "graphics-api",
];

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

pub struct Tuning {
    player_flags: FastFlags,
    studio_flags: FastFlags,
    fastest_gpu: bool,
    compressed: bool,
}

impl Tuning {
    pub fn wanted_by(state: &AppState) -> Self {
        let flags = state.fast_flags();
        Self {
            player_flags: state
                .graphics_api()
                .applied_to(match GraphicsPreset::chosen_in(state) {
                    Some(preset) => preset.applied_to(flags),
                    None => flags,
                }),
            studio_flags: state.studio_fast_flags(),
            fastest_gpu: state.performance_boost(),
            compressed: state.compress_roblox(),
        }
    }

    pub fn apply(&self) -> anyhow::Result<()> {
        let _tuning = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        for player in roblox::executables(Client::Player) {
            client_settings::write(&player, &self.player_flags)?;
            if self.fastest_gpu {
                gpu_preference::set_high_performance_gpu(&player, true)?;
            }
            if self.compressed {
                compression::set(&player, true)?;
            }
        }
        for studio in roblox::executables(Client::Studio) {
            client_settings::write(&studio, &self.studio_flags)?;
        }
        Ok(())
    }
}

pub fn initialize(state: &AppState) {
    state.follow_properties(&PROPERTIES_THAT_DECIDE_FLAGS, apply_quietly);
    state.connect_performance_boost_notify(|state| {
        if state.performance_boost() {
            apply_quietly(state);
        } else {
            for_each_player_quietly(state, |player| {
                gpu_preference::set_high_performance_gpu(player, false)
            });
        }
    });
    state.connect_compress_roblox_notify(|state| {
        let compressed = state.compress_roblox();
        for_each_player_quietly(state, move |player| compression::set(player, compressed));
    });
}

pub fn apply_quietly(state: &AppState) {
    let tuning = Tuning::wanted_by(state);
    log_failure_of(state, move || tuning.apply());
}

fn for_each_player_quietly(
    state: &AppState,
    change: impl Fn(&PathBuf) -> anyhow::Result<()> + Send + 'static,
) {
    log_failure_of(state, move || {
        let _tuning = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        roblox::executables(Client::Player)
            .iter()
            .try_for_each(change)
    });
}

fn log_failure_of(state: &AppState, work: impl FnOnce() -> anyhow::Result<()> + Send + 'static) {
    let state = state.clone();
    run_quietly(work, move |result| {
        if let Err(error) = result {
            state.append_log(&format!("Couldn't tune Roblox: {error:#}\n"));
        }
    });
}
