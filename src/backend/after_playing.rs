use super::{account, cache, prefix};
use crate::state::AppState;
use std::path::PathBuf;

pub struct Cleanup {
    prefix_directory: PathBuf,
    clears_traces: bool,
    signs_out: bool,
}

impl Cleanup {
    pub fn wanted_by(state: &AppState) -> Option<Self> {
        let cleanup = Self {
            prefix_directory: prefix::directory_for(&state.prefix())?,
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
            && let Err(error) = cache::remove_traces(&self.prefix_directory)
        {
            failures.push(format!("{error:#}"));
        }
        failures
    }
}
