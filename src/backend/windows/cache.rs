use super::background::{run_quietly, run_task};
use super::file_removal::{entries_of, is_older_than, remove_all};
use super::roblox;
use crate::localization::tr;
use crate::state::AppState;
use std::path::{Path, PathBuf};
use std::time::Duration;

const LOGS_DIRECTORY: &str = "logs";
const TEMPORARY_FILES: &str = "Roblox";
const LOGS_ARE_KEPT_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const CACHED_ENTRIES: [&str; 7] = [
    "OTAPatchBackups",
    "rbx-storage",
    "rbx-storage-sc",
    "rbx-storage.id",
    "rbx-storage.db",
    "rbx-storage.db-shm",
    "rbx-storage.db-wal",
];

pub fn logs_directory() -> Option<PathBuf> {
    Some(roblox::data_directory()?.join(LOGS_DIRECTORY))
}

pub fn clear(state: &AppState, when_finished: impl FnOnce(u64) + 'static) {
    if state.busy() {
        return;
    }
    if state.running() {
        state.report_error(tr("Quit Roblox before you clear its cache."));
        return;
    }
    run_task(
        state,
        |progress| {
            progress.step(tr("Emptying the Roblox cache"));
            remove_all(cached_paths())
        },
        move |_, freed| when_finished(freed),
    );
}

pub fn remove_old_logs_quietly(state: &AppState) {
    if !state.clear_old_logs() || state.running() {
        return;
    }
    run_quietly(
        || {
            let old_logs = logs_directory()
                .map(|logs| entries_of(&logs))
                .unwrap_or_default()
                .into_iter()
                .filter(|log| is_older_than(log, LOGS_ARE_KEPT_FOR))
                .collect();
            remove_all(old_logs)
        },
        |removed| {
            if let Err(error) = removed {
                eprintln!("Couldn't delete old logs: {error:#}");
            }
        },
    );
}

pub fn remove_traces() -> anyhow::Result<u64> {
    let mut paths = cached_paths();
    paths.extend(logs_directory());
    remove_all(paths)
}

fn cached_paths() -> Vec<PathBuf> {
    roblox::data_directory()
        .map(|data| cached_paths_in(&data, &std::env::temp_dir()))
        .unwrap_or_default()
}

fn cached_paths_in(data: &Path, temporary: &Path) -> Vec<PathBuf> {
    CACHED_ENTRIES
        .iter()
        .map(|entry| data.join(entry))
        .chain([temporary.join(TEMPORARY_FILES)])
        .collect()
}
