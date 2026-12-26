use super::prefix;
use crate::state::AppState;
use gtk::glib;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const USERS_INSIDE_PREFIX: &str = "root/Users";
const CAPTURES_FOLDER: &str = "Roblox";
const PICTURE_EXTENSIONS: [&str; 3] = ["png", "jpg", "jpeg"];
const MOST_SHOWN: usize = 60;

pub fn newest(state: &AppState) -> Vec<PathBuf> {
    let mut pictures: Vec<(SystemTime, PathBuf)> = folders(state)
        .iter()
        .flat_map(|folder| pictures_in(folder))
        .collect();
    pictures.sort_by(|first, second| second.cmp(first));
    pictures.truncate(MOST_SHOWN);
    pictures.into_iter().map(|(_, picture)| picture).collect()
}

fn folders(state: &AppState) -> Vec<PathBuf> {
    let inside_prefix = prefix::directory_for(&state.prefix())
        .and_then(|prefix| fs::read_dir(prefix.join(USERS_INSIDE_PREFIX)).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|user| user.path().join("Pictures").join(CAPTURES_FOLDER));
    let on_this_computer = glib::user_special_dir(glib::UserDirectory::Pictures)
        .map(|pictures| pictures.join(CAPTURES_FOLDER));

    let mut folders: Vec<PathBuf> = inside_prefix
        .chain(on_this_computer)
        .filter_map(|folder| folder.canonicalize().ok())
        .collect();
    folders.sort();
    folders.dedup();
    folders
}

fn pictures_in(folder: &Path) -> Vec<(SystemTime, PathBuf)> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    PICTURE_EXTENSIONS.contains(&extension.to_lowercase().as_str())
                })
        })
        .filter_map(|path| Some((path.metadata().ok()?.modified().ok()?, path)))
        .collect()
}
