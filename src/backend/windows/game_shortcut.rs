use anyhow::Context;
use gtk::glib;
use std::fs;
use std::path::PathBuf;

const FORBIDDEN_IN_FILE_NAMES: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
const LONGEST_NAME: usize = 80;
const NAME_WITHOUT_LETTERS: &str = "Roblox game";

pub fn add_to_desktop(place_id: u64, title: &str) -> anyhow::Result<PathBuf> {
    let desktop = glib::user_special_dir(glib::UserDirectory::Desktop)
        .context("Windows didn't say where your desktop is")?;
    let shortcut = desktop.join(format!("{}.url", file_name(title)));
    fs::write(&shortcut, contents(place_id))
        .with_context(|| format!("Couldn't create {}", shortcut.display()))?;
    Ok(shortcut)
}

fn contents(place_id: u64) -> String {
    let icon = std::env::current_exe().unwrap_or_default();
    format!(
        "[InternetShortcut]\r\nURL=roblox://placeId={place_id}\r\nIconFile={}\r\nIconIndex=0\r\n",
        icon.display()
    )
}

fn file_name(title: &str) -> String {
    let name: String = title
        .chars()
        .filter(|character| !character.is_control() && !FORBIDDEN_IN_FILE_NAMES.contains(character))
        .take(LONGEST_NAME)
        .collect();
    let name = name.trim_matches([' ', '.']);
    if name.is_empty() {
        NAME_WITHOUT_LETTERS.to_owned()
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_titles_become_valid_file_names() {
        assert_eq!(file_name("[NEW] Flex: FPS? "), "[NEW] Flex FPS");
        assert_eq!(file_name("???"), NAME_WITHOUT_LETTERS);
        assert!(contents(42).contains("URL=roblox://placeId=42\r\n"));
    }
}
