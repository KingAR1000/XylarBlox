use super::{account, cache, launch, prefix, side_windows};
use crate::state::AppState;
use std::path::PathBuf;

pub struct Cleanup {
    prefix_directory: PathBuf,
    log_file: PathBuf,
    clears_traces: bool,
    signs_out: bool,
}

impl Cleanup {
    pub fn wanted_by(state: &AppState) -> Option<Self> {
        Self::of(
            state,
            prefix::directory_for(&state.prefix())?,
            launch::log_file(),
        )
    }

    pub fn wanted_in(state: &AppState, prefix_directory: PathBuf) -> Option<Self> {
        let log_file = prefix_directory.join(side_windows::LOG_FILE);
        Self::of(state, prefix_directory, log_file)
    }

    fn of(state: &AppState, prefix_directory: PathBuf, log_file: PathBuf) -> Option<Self> {
        let cleanup = Self {
            prefix_directory,
            log_file,
            clears_traces: state.clear_traces_after_playing(),
            signs_out: state.sign_out_after_playing(),
        };
        (cleanup.clears_traces || cleanup.signs_out).then_some(cleanup)
    }

    pub fn run(&self) -> Vec<String> {
        let mut failures = Vec::new();
        if self.signs_out {
            failures.extend(account::remove_session(&self.prefix_directory));
        }
        if self.clears_traces
            && let Err(error) = cache::remove_traces(&self.prefix_directory, &self.log_file)
        {
            failures.push(format!("{error:#}"));
        }
        failures
    }
}
