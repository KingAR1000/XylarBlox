use super::launch;
use crate::state::{AppState, Client};
use crate::utils::{find_in_path, is_executable_file};
use anyhow::Context;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const PROGRAM: &str = "gamescope";
const FLATPAK_PROGRAM: &str = "/usr/lib/extensions/vulkan/gamescope/bin/gamescope";
const EXIT_STATUS_FILE: &str = "xylarblox-gamescope-status";
const SUCCESS: &str = "0";
const RUN_THEN_LET_GAMESCOPE_CLOSE: &str = r#"status_file=$1
shift
"$@"
status=$?
echo "$status" > "$status_file"
"$0" server --stop > /dev/null 2>&1
exit "$status""#;

#[derive(Clone, Copy)]
struct Screen {
    width: u32,
    height: u32,
    refresh_rate: Option<u32>,
}

pub fn is_installed() -> bool {
    program().is_some()
}

pub fn is_used(state: &AppState, client: Client) -> bool {
    state.gamescope()
        && client == Client::Player
        && !state.vr()
        && !launch::launch_wrapper_for(state, client).contains(PROGRAM)
}

pub fn command_words(state: &AppState, rosemary: &Path) -> anyhow::Result<Vec<OsString>> {
    let program = program().context(
        "Gamescope isn't installed. Install the gamescope package, or turn it off in Settings.",
    )?;
    let status_file = exit_status_file();
    forget_exit_status(&status_file)?;

    let mut words = vec![program.into_os_string()];
    words.extend(options(state, current_screen()).into_iter().map(Into::into));
    words.extend(["--", "sh", "-c", RUN_THEN_LET_GAMESCOPE_CLOSE].map(Into::into));
    words.push(rosemary.into());
    words.push(status_file.into());
    Ok(words)
}

pub fn refresh_rate() -> Option<u32> {
    current_screen()?.refresh_rate
}

pub fn roblox_failed() -> bool {
    fs::read_to_string(exit_status_file()).is_ok_and(|status| status.trim() != SUCCESS)
}

fn options(state: &AppState, screen: Option<Screen>) -> Vec<String> {
    let mut options = Vec::new();
    if let Some(screen) = screen {
        let percent = state.gamescope_resolution().percent();
        for (option, pixels) in [
            ("-W", screen.width),
            ("-H", screen.height),
            ("-w", even_share(screen.width, percent)),
            ("-h", even_share(screen.height, percent)),
        ] {
            options.extend([option.to_owned(), pixels.to_string()]);
        }
    }
    options.extend([
        "-F".to_owned(),
        state.gamescope_upscaler().gamescope_name().to_owned(),
    ]);
    if state.gamescope_fullscreen() {
        options.push("-f".to_owned());
    }
    options
}

fn even_share(pixels: u32, percent: u32) -> u32 {
    (pixels * percent).div_ceil(100).next_multiple_of(2)
}

fn current_screen() -> Option<Screen> {
    let display = gdk::Display::default()?;
    let monitor = gio::Application::default()
        .and_downcast::<gtk::Application>()
        .and_then(|application| application.windows().into_iter().next())
        .and_then(|window| window.surface())
        .and_then(|surface| display.monitor_at_surface(&surface))
        .or_else(|| display.monitors().item(0).and_downcast())?;
    let size = monitor.geometry();
    let in_pixels = |length: i32| (f64::from(length) * monitor.scale()).round() as u32;
    let refresh_rate = (f64::from(monitor.refresh_rate()) / 1000.0).round() as u32;
    Some(Screen {
        width: in_pixels(size.width()),
        height: in_pixels(size.height()),
        refresh_rate: (refresh_rate > 0).then_some(refresh_rate),
    })
}

fn program() -> Option<PathBuf> {
    find_in_path(PROGRAM).or_else(|| {
        Some(PathBuf::from(FLATPAK_PROGRAM)).filter(|program| is_executable_file(program))
    })
}

fn exit_status_file() -> PathBuf {
    glib::user_runtime_dir().join(EXIT_STATUS_FILE)
}

fn forget_exit_status(status_file: &Path) -> std::io::Result<()> {
    match fs::remove_file(status_file) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{GameResolution, Upscaler};
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    const FULL_HD: Screen = Screen {
        width: 1920,
        height: 1080,
        refresh_rate: Some(144),
    };

    #[test]
    fn roblox_is_drawn_smaller_and_shown_at_the_screen_size() {
        let state: AppState = glib::Object::new();
        state.set_gamescope_resolution(GameResolution::Balanced);
        state.set_gamescope_upscaler(Upscaler::Nis);
        state.set_gamescope_fullscreen(true);
        assert_eq!(
            options(&state, Some(FULL_HD)).join(" "),
            "-W 1920 -H 1080 -w 1288 -h 724 -F nis -f"
        );
        assert_eq!(options(&state, None).join(" "), "-F nis -f");
    }

    #[test]
    fn studio_vr_and_a_gamescope_of_the_users_own_are_left_alone() {
        let state: AppState = glib::Object::new();
        state.set_gamescope(true);
        assert!(is_used(&state, Client::Player));
        assert!(!is_used(&state, Client::Studio));
        state.set_launch_wrapper("gamemoderun gamescope -f --");
        assert!(!is_used(&state, Client::Player));
        state.set_launch_wrapper("gamemoderun");
        assert!(is_used(&state, Client::Player));
        state.set_vr(true);
        assert!(!is_used(&state, Client::Player));
    }

    #[test]
    fn robloxs_exit_status_survives_and_its_server_is_stopped() {
        let folder = std::env::temp_dir().join(format!("xylarblox-gs-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let rosemary = folder.join("rosemary");
        fs::write(
            &rosemary,
            "#!/bin/sh\n[ \"$1\" = server ] && touch \"$(dirname \"$0\")/stopped\" && exit 0\nexit 3\n",
        )
        .unwrap();
        fs::set_permissions(&rosemary, fs::Permissions::from_mode(0o755)).unwrap();
        let status_file = folder.join("status");
        let status = Command::new("sh")
            .args(["-c", RUN_THEN_LET_GAMESCOPE_CLOSE])
            .args([&rosemary, &status_file])
            .args(["env", "A=b"])
            .args([&rosemary, Path::new("game")])
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(3));
        assert_eq!(fs::read_to_string(&status_file).unwrap().trim(), "3");
        assert!(folder.join("stopped").exists());
        fs::remove_dir_all(&folder).unwrap();
    }
}
