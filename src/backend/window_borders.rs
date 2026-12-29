use crate::state::TitleBar;
use gtk::glib;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::{DirBuilderExt, symlink};
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "xylarblox-window-borders";
const DECORATIONS_VARIABLE: &str = "ROSEMARY_DECORATIONS";
const PLUGIN_FOLDER_VARIABLE: &str = "LIBDECOR_PLUGIN_DIR";
const PLUGIN_THAT_CAN_SHARE_ROBLOX_WITH_GTK4: &str = "libdecor-cairo.so";
const PLUGIN_FOLDERS: [&str; 5] = [
    "/usr/lib64/libdecor/plugins-1",
    "/usr/lib/libdecor/plugins-1",
    "/usr/lib/x86_64-linux-gnu/libdecor/plugins-1",
    "/usr/lib/aarch64-linux-gnu/libdecor/plugins-1",
    "/usr/local/lib/libdecor/plugins-1",
];
const DESKTOP_WITHOUT_WINDOW_BORDERS: &str = "GNOME";

pub fn environment(title_bar: TitleBar, inside_gamescope: bool) -> Vec<(&'static str, String)> {
    if inside_gamescope {
        return vec![drawn_by(TitleBar::System)];
    }
    if title_bar == TitleBar::MacStyle || std::env::var_os(PLUGIN_FOLDER_VARIABLE).is_some() {
        return vec![drawn_by(title_bar)];
    }
    let plugin = PLUGIN_FOLDERS
        .iter()
        .map(|folder| Path::new(folder).join(PLUGIN_THAT_CAN_SHARE_ROBLOX_WITH_GTK4))
        .find(|plugin| plugin.is_file());
    let folder = plugin.and_then(|plugin| {
        folder_with_only(&plugin, &glib::user_runtime_dir().join(FOLDER))
            .inspect_err(|error| eprintln!("Couldn't prepare the window borders: {error}"))
            .ok()
    });
    system_borders(folder, desktop_draws_no_borders())
}

fn system_borders(
    folder: Option<PathBuf>,
    desktop_draws_no_borders: bool,
) -> Vec<(&'static str, String)> {
    match folder {
        Some(folder) => vec![
            drawn_by(TitleBar::System),
            (PLUGIN_FOLDER_VARIABLE, folder.display().to_string()),
        ],
        None if desktop_draws_no_borders => vec![drawn_by(TitleBar::MacStyle)],
        None => vec![drawn_by(TitleBar::System)],
    }
}

fn drawn_by(title_bar: TitleBar) -> (&'static str, String) {
    let value = match title_bar {
        TitleBar::MacStyle => "client",
        TitleBar::System => "server",
    };
    (DECORATIONS_VARIABLE, value.to_owned())
}

fn folder_with_only(plugin: &Path, folder: &Path) -> io::Result<PathBuf> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let link = folder.join(PLUGIN_THAT_CAN_SHARE_ROBLOX_WITH_GTK4);
    if fs::read_link(&link).ok().as_deref() != Some(plugin) {
        match fs::remove_file(&link) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => symlink(plugin, &link)?,
        }
    }
    Ok(folder.to_owned())
}

fn desktop_draws_no_borders() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
        && std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|desktops| names_gnome(&desktops))
}

fn names_gnome(desktops: &str) -> bool {
    desktops
        .split(':')
        .any(|desktop| desktop.eq_ignore_ascii_case(DESKTOP_WITHOUT_WINDOW_BORDERS))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decorations(environment: &[(&str, String)]) -> String {
        environment[0].1.clone()
    }

    #[test]
    fn system_borders_never_load_the_gtk3_plugin() {
        let root = std::env::temp_dir().join(format!("xylar-borders-{}", std::process::id()));
        for plugin in ["/first/libdecor-cairo.so", "/second/libdecor-cairo.so"] {
            let folder = folder_with_only(Path::new(plugin), &root).unwrap();
            let links: Vec<PathBuf> = fs::read_dir(&folder)
                .unwrap()
                .map(|entry| fs::read_link(entry.unwrap().path()).unwrap())
                .collect();
            assert_eq!(links, [Path::new(plugin)]);
        }
        fs::remove_dir_all(&root).unwrap();

        let environment = system_borders(Some(root.clone()), true);
        assert_eq!(decorations(&environment), "server");
        assert_eq!(
            environment[1],
            (PLUGIN_FOLDER_VARIABLE, root.display().to_string())
        );
    }

    #[test]
    fn a_desktop_without_borders_gets_the_mac_ones_when_no_plugin_is_safe() {
        assert_eq!(decorations(&system_borders(None, true)), "client");
        assert_eq!(decorations(&system_borders(None, false)), "server");
        assert!(names_gnome("ubuntu:GNOME"));
        assert!(!names_gnome("KDE"));
    }

    #[test]
    fn gamescope_and_the_mac_style_need_no_plugin() {
        let in_gamescope = environment(TitleBar::MacStyle, true);
        assert_eq!(
            (in_gamescope.len(), decorations(&in_gamescope)),
            (1, "server".to_owned())
        );
        let mac_style = environment(TitleBar::MacStyle, false);
        assert_eq!(
            (mac_style.len(), decorations(&mac_style)),
            (1, "client".to_owned())
        );
    }
}
