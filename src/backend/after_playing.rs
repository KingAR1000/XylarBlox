use super::{account, android, cache, launch, prefix, side_windows};
use crate::state::AppState;
use std::path::PathBuf;

pub enum Cleanup {
    InPrefix {
        prefix_directory: PathBuf,
        log_file: PathBuf,
        clears_traces: bool,
        signs_out: bool,
    },
    OfAndroid,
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

    pub fn wanted_on_android(state: &AppState) -> Option<Self> {
        state
            .clear_traces_after_playing()
            .then_some(Self::OfAndroid)
    }

    fn of(state: &AppState, prefix_directory: PathBuf, log_file: PathBuf) -> Option<Self> {
        let clears_traces = state.clear_traces_after_playing();
        let signs_out = state.sign_out_after_playing();
        (clears_traces || signs_out).then_some(Self::InPrefix {
            prefix_directory,
            log_file,
            clears_traces,
            signs_out,
        })
    }

    pub fn run(&self) -> Vec<String> {
        let mut failures = Vec::new();
        let traces = match self {
            Self::InPrefix {
                prefix_directory,
                log_file,
                clears_traces,
                signs_out,
            } => {
                if *signs_out {
                    failures.extend(account::remove_session(prefix_directory));
                }
                clears_traces.then(|| cache::remove_traces(prefix_directory, log_file))
            }
            Self::OfAndroid => Some(android::remove_traces()),
        };
        if let Some(Err(error)) = traces {
            failures.push(format!("{error:#}"));
        }
        failures
    }
}
