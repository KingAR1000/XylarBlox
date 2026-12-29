use super::{paths, session_vault, web_window, window_borders};
use crate::utils::{find_in_path, is_running_in_flatpak};
use anyhow::Context;
use gtk::glib;
use std::env;
use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const PROGRAM: &str = "bwrap";
const PROGRAMS_DIRECTORY: &str = "bin";
const OTHER_DRIVE_DIRECTORIES: [&str; 3] = ["/media", "/mnt", "/run/media"];
const READABLE_IN_HOME: [&str; 5] = [
    ".Xauthority",
    ".drirc",
    ".fonts",
    ".local/share/fonts",
    ".local/share/vulkan",
];
const READABLE_IN_CONFIG: [&str; 4] = ["MangoHud", "fontconfig", "pulse", "vulkan"];
const WRITABLE_IN_CACHE: [&str; 6] = [
    "fontconfig",
    "mesa_shader_cache",
    "mesa_shader_cache_db",
    "nvidia",
    "radv_builtin_shaders",
    "rosemary",
];
const SHARED_RUNTIME_FOLDERS: [&str; 4] = [
    "rosemary",
    web_window::SOCKET_FOLDER,
    session_vault::MEMORY_FOLDER,
    window_borders::FOLDER,
];
const SHARED_RUNTIME_SOCKETS: [&str; 4] = ["pipewire-0", "pulse", "gamescope-0", "gamescope-1"];
const SYSTEM_BUS_DIRECTORY: &str = "/run/dbus";
const NOWHERE: &str = "unix:path=/dev/null";

pub fn is_available() -> bool {
    static AVAILABLE: OnceLock<bool> = OnceLock::new();
    *AVAILABLE.get_or_init(|| {
        !is_running_in_flatpak()
            && Command::new(PROGRAM)
                .args(["--dev-bind", "/", "/", "true"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|status| status.success())
    })
}

pub fn command_words(
    rosemary: &Path,
    prefix_directory: &Path,
    hides_desktop: bool,
) -> anyhow::Result<Vec<OsString>> {
    anyhow::ensure!(
        is_available(),
        "Your files can't be hidden from Roblox because Bubblewrap isn't working here. Install bubblewrap, or turn off \"Hide my files from Roblox\" in Settings."
    );
    let program = find_in_path(PROGRAM).context("Bubblewrap is missing.")?;
    let home = glib::home_dir();
    let cache = glib::user_cache_dir();
    fs::create_dir_all(prefix_directory)?;

    let mut sandbox = Sandbox::hiding(&home);
    for path in READABLE_IN_HOME {
        sandbox.show_if_present(&home.join(path));
    }
    for path in READABLE_IN_CONFIG {
        sandbox.show_if_present(&glib::user_config_dir().join(path));
    }
    for path in WRITABLE_IN_CACHE {
        sandbox.share_folder(&cache.join(path))?;
    }
    sandbox.show(&paths::roblox_directory());
    sandbox.show(&runner_files(
        &resolved(rosemary),
        &[&resolved(&home), &resolved(&glib::user_data_dir())],
    ));
    sandbox.show(rosemary);
    sandbox.share(prefix_directory);
    if hides_desktop {
        sandbox.hide_desktop(&glib::user_runtime_dir())?;
    }

    Ok(std::iter::once(program.into_os_string())
        .chain(sandbox.arguments)
        .collect())
}

struct Sandbox {
    home: PathBuf,
    resolved_home: PathBuf,
    arguments: Vec<OsString>,
}

impl Sandbox {
    fn hiding(home: &Path) -> Self {
        let resolved_home = resolved(home);
        let mut sandbox = Self {
            home: home.to_owned(),
            resolved_home: resolved_home.clone(),
            arguments: ["--die-with-parent", "--dev-bind", "/", "/"]
                .map(OsString::from)
                .into(),
        };
        for directory in OTHER_DRIVE_DIRECTORIES
            .into_iter()
            .map(Path::new)
            .filter(|directory| directory.is_dir())
        {
            sandbox.empty(directory);
        }
        sandbox.empty(&resolved_home);
        sandbox.arguments.push("--chdir".into());
        sandbox.arguments.push(resolved_home.into());
        sandbox
    }

    fn empty(&mut self, directory: &Path) {
        self.arguments.push("--tmpfs".into());
        self.arguments.push(directory.into());
    }

    fn hide_desktop(&mut self, runtime_directory: &Path) -> anyhow::Result<()> {
        for folder in SHARED_RUNTIME_FOLDERS {
            create_private_folder(&runtime_directory.join(folder))?;
        }
        self.arguments
            .extend(["--perms", "0700"].map(OsString::from));
        self.empty(runtime_directory);
        let compositor = env::var_os("WAYLAND_DISPLAY").map(PathBuf::from);
        for path in SHARED_RUNTIME_FOLDERS
            .into_iter()
            .chain(SHARED_RUNTIME_SOCKETS)
            .map(PathBuf::from)
            .chain(compositor)
        {
            self.share_if_present(&runtime_directory.join(path));
        }
        if let Some(x_authority) = env::var_os("XAUTHORITY") {
            self.show_if_present(Path::new(&x_authority));
        }
        if Path::new(SYSTEM_BUS_DIRECTORY).is_dir() {
            self.empty(Path::new(SYSTEM_BUS_DIRECTORY));
        }
        self.arguments
            .extend(["--setenv", "DBUS_SESSION_BUS_ADDRESS", NOWHERE].map(OsString::from));
        self.arguments
            .extend(["--unsetenv", "SSH_AUTH_SOCK"].map(OsString::from));
        Ok(())
    }

    fn share_folder(&mut self, path: &Path) -> anyhow::Result<()> {
        fs::create_dir_all(path)?;
        self.share(path);
        Ok(())
    }

    fn show(&mut self, path: &Path) {
        self.bind("--ro-bind", path);
    }

    fn show_if_present(&mut self, path: &Path) {
        self.bind("--ro-bind-try", path);
    }

    fn share(&mut self, path: &Path) {
        self.bind("--bind", path);
    }

    fn share_if_present(&mut self, path: &Path) {
        self.bind("--bind-try", path);
    }

    fn bind(&mut self, option: &str, path: &Path) {
        let seen_at = match path.strip_prefix(&self.home) {
            Ok(inside_home) => self.resolved_home.join(inside_home),
            Err(_) => path.to_owned(),
        };
        self.arguments
            .extend([option.into(), resolved(path).into(), seen_at.into()]);
    }
}

fn runner_files(rosemary: &Path, personal_folders: &[&Path]) -> PathBuf {
    let directory = rosemary.parent().map(|parent| {
        if parent.ends_with(PROGRAMS_DIRECTORY) {
            parent.parent().unwrap_or(parent)
        } else {
            parent
        }
    });
    match directory {
        Some(directory)
            if !personal_folders
                .iter()
                .any(|personal| personal.starts_with(directory)) =>
        {
            directory.to_owned()
        }
        _ => rosemary.to_owned(),
    }
}

fn create_private_folder(path: &Path) -> std::io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(path)
}

fn resolved(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_runner_never_brings_the_whole_home_folder_along() {
        let home = Path::new("/nowhere/someone");
        let data = home.join(".local/share");
        let personal = [home, data.as_path()];
        assert_eq!(
            runner_files(Path::new("/nowhere/someone/runner/bin/rosemary"), &personal),
            Path::new("/nowhere/someone/runner")
        );
        assert_eq!(
            runner_files(Path::new("/nowhere/someone/tools/rosemary"), &personal),
            Path::new("/nowhere/someone/tools")
        );
        for beside_personal_files in ["bin/rosemary", "rosemary", ".local/bin/rosemary"] {
            let rosemary = home.join(beside_personal_files);
            assert_eq!(runner_files(&rosemary, &personal), rosemary);
        }
    }

    #[test]
    fn only_shared_folders_can_be_seen_or_changed() {
        if !is_available() {
            return;
        }
        let home = std::env::temp_dir().join(format!("xylarblox-isolation-{}", std::process::id()));
        for directory in ["shown", "shared", "secret"] {
            fs::create_dir_all(home.join(directory)).unwrap();
        }
        let mut sandbox = Sandbox::hiding(&home);
        sandbox.show(&home.join("shown"));
        sandbox.share(&home.join("shared"));
        sandbox.show_if_present(&home.join("missing"));

        let script =
            "test ! -e secret && test ! -e missing && touch shared/new && ! touch shown/new";
        let status = Command::new(PROGRAM)
            .args(&sandbox.arguments)
            .args(["sh", "-c", script])
            .stderr(Stdio::null())
            .status()
            .unwrap();

        assert!(status.success());
        assert!(home.join("shared/new").exists());
        assert!(home.join("secret").exists());
        fs::remove_dir_all(&home).unwrap();
    }
    #[test]
    fn a_hidden_desktop_keeps_only_sound_and_picture() {
        if !is_available() {
            return;
        }
        let home = std::env::temp_dir().join(format!("xylarblox-desktop-{}", std::process::id()));
        let runtime = home.join("runtime");
        for directory in ["pulse", "gnupg"] {
            fs::create_dir_all(runtime.join(directory)).unwrap();
        }
        fs::write(runtime.join("bus"), "").unwrap();
        let mut sandbox = Sandbox::hiding(&home);
        sandbox.hide_desktop(&runtime).unwrap();

        let output = Command::new(PROGRAM)
            .args(&sandbox.arguments)
            .args(["sh", "-c", "ls runtime; echo $DBUS_SESSION_BUS_ADDRESS"])
            .output()
            .unwrap();
        fs::remove_dir_all(&home).unwrap();

        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!(
                "pulse\nrosemary\n{}\n{}\n{}\n{NOWHERE}\n",
                session_vault::MEMORY_FOLDER,
                web_window::SOCKET_FOLDER,
                window_borders::FOLDER
            )
        );
    }
}
