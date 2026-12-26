use super::paths;
use crate::state::AppState;
use gtk::glib;
use gtk::prelude::*;
use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const ONLY_THE_OWNER: u32 = 0o700;
const READABLE_BY_EVERYONE: u32 = 0o755;

pub fn initialize(state: &AppState) {
    if state.lock_data_folders() {
        apply(state);
    }
    state.connect_notify_local(Some("lock-data-folders"), |state, _| apply(state));
}

fn apply(state: &AppState) {
    let mode = if state.lock_data_folders() {
        ONLY_THE_OWNER
    } else {
        READABLE_BY_EVERYONE
    };
    for folder in folders() {
        if let Err(error) = set_mode(&folder, mode) {
            state.report_error(&format!(
                "The access rights of {} couldn't be changed: {error}",
                folder.display()
            ));
        }
    }
}

fn folders() -> [PathBuf; 3] {
    [
        paths::xylarblox_data_directory(),
        glib::user_config_dir().join("xylarblox"),
        glib::user_cache_dir().join("xylarblox"),
    ]
}

fn set_mode(folder: &Path, mode: u32) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    fs::set_permissions(folder, Permissions::from_mode(mode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_folder_is_created_locked() {
        let folder = std::env::temp_dir().join(format!("xylarblox-locked-{}", std::process::id()));
        set_mode(&folder, ONLY_THE_OWNER).unwrap();
        let mode = fs::metadata(&folder).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, ONLY_THE_OWNER);
        fs::remove_dir(&folder).unwrap();
    }
}
