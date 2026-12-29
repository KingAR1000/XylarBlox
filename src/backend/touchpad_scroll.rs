use super::paths;
use gtk::gio;
use gtk::prelude::*;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

const LIBRARY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libxylarblox_touchpad_scroll.so"));
const LIBRARY_NAME: &str = "libxylarblox_touchpad_scroll.so";
const PRELOAD_VARIABLE: &str = "LD_PRELOAD";
const SEPARATES_LIBRARIES: [char; 2] = [':', ' '];
const EXTRA_PRIVILEGES: &str = "xattr-sys::security.capability";

pub struct Preload {
    pub before_gamescope: Vec<OsString>,
    pub before_roblox: Vec<OsString>,
}

pub fn works_with(gamescope: &Path) -> bool {
    !LIBRARY.is_empty() && !has_extra_privileges(gamescope)
}

pub fn preload(chosen_by_user: Option<String>) -> anyhow::Result<Preload> {
    let library = installed_library()?;
    let already_loaded = chosen_by_user
        .or_else(|| std::env::var(PRELOAD_VARIABLE).ok())
        .filter(|libraries| !libraries.is_empty());
    Ok(words_loading(&library, already_loaded))
}

fn words_loading(library: &Path, already_loaded: Option<String>) -> Preload {
    let library = library.display();
    let (all, others) = match already_loaded {
        Some(others) => (
            format!("{library}:{others}"),
            vec![format!("{PRELOAD_VARIABLE}={others}")],
        ),
        None => (
            library.to_string(),
            vec!["-u".to_owned(), PRELOAD_VARIABLE.to_owned()],
        ),
    };
    let through_env = |words: Vec<String>| {
        std::iter::once("env".to_owned())
            .chain(words)
            .map(OsString::from)
            .collect()
    };
    Preload {
        before_gamescope: through_env(vec![format!("{PRELOAD_VARIABLE}={all}")]),
        before_roblox: through_env(others),
    }
}

fn installed_library() -> anyhow::Result<PathBuf> {
    let directory = paths::xylarblox_data_directory();
    let path = directory.join(LIBRARY_NAME);
    anyhow::ensure!(
        !path.to_string_lossy().contains(SEPARATES_LIBRARIES),
        "{} can't be preloaded",
        path.display()
    );
    if fs::read(&path).ok().as_deref() != Some(LIBRARY) {
        fs::create_dir_all(&directory)?;
        let unfinished = path.with_extension("partial");
        fs::write(&unfinished, LIBRARY)?;
        fs::rename(&unfinished, &path)?;
    }
    Ok(path)
}

fn has_extra_privileges(program: &Path) -> bool {
    gio::File::for_path(program)
        .query_info(
            EXTRA_PRIVILEGES,
            gio::FileQueryInfoFlags::NONE,
            gio::Cancellable::NONE,
        )
        .is_ok_and(|information| information.has_attribute(EXTRA_PRIVILEGES))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(words: &[OsString]) -> Vec<&str> {
        words.iter().map(|word| word.to_str().unwrap()).collect()
    }

    #[test]
    fn only_gamescope_loads_the_library() {
        let preload = words_loading(Path::new("/data/scroll.so"), None);
        assert_eq!(
            words(&preload.before_gamescope),
            ["env", "LD_PRELOAD=/data/scroll.so"]
        );
        assert_eq!(words(&preload.before_roblox), ["env", "-u", "LD_PRELOAD"]);
    }

    #[test]
    fn libraries_chosen_by_the_user_still_reach_roblox() {
        let preload = words_loading(Path::new("/data/scroll.so"), Some("/a.so".to_owned()));
        assert_eq!(
            words(&preload.before_gamescope),
            ["env", "LD_PRELOAD=/data/scroll.so:/a.so"]
        );
        assert_eq!(words(&preload.before_roblox), ["env", "LD_PRELOAD=/a.so"]);
    }

    #[test]
    fn the_library_is_part_of_the_launcher() {
        let entry_point = b"wl_proxy_add_listener\0";
        assert!(
            LIBRARY
                .windows(entry_point.len())
                .any(|bytes| bytes == entry_point)
        );
    }

    #[test]
    fn a_program_without_privileges_can_be_helped() {
        assert!(!has_extra_privileges(Path::new("/proc/self/exe")));
    }
}
