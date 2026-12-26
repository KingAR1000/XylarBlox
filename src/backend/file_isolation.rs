use super::paths;
use crate::utils::{find_in_path, is_running_in_flatpak};
use anyhow::Context;
use gtk::glib;
use std::ffi::OsString;
use std::fs;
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
const WRITABLE_IN_CACHE: [&str; 5] = [
    "fontconfig",
    "mesa_shader_cache",
    "mesa_shader_cache_db",
    "nvidia",
    "radv_builtin_shaders",
];
const ROSEMARY_CACHE: &str = "rosemary";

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

pub fn command_words(rosemary: &Path, prefix_directory: &Path) -> anyhow::Result<Vec<OsString>> {
    anyhow::ensure!(
        is_available(),
        "Your files can't be hidden from Roblox because Bubblewrap isn't working here. Install bubblewrap, or turn off \"Hide my files from Roblox\" in Settings."
    );
    let program = find_in_path(PROGRAM).context("Bubblewrap is missing.")?;
    let home = glib::home_dir();
    let cache = glib::user_cache_dir();
    let rosemary_cache = cache.join(ROSEMARY_CACHE);
    fs::create_dir_all(&rosemary_cache)?;
    fs::create_dir_all(prefix_directory)?;

    let mut sandbox = Sandbox::hiding(&home);
    for path in READABLE_IN_HOME {
        sandbox.show_if_present(&home.join(path));
    }
    for path in READABLE_IN_CONFIG {
        sandbox.show_if_present(&glib::user_config_dir().join(path));
    }
    for path in WRITABLE_IN_CACHE {
        sandbox.share_if_present(&cache.join(path));
    }
    sandbox.share(&rosemary_cache);
    sandbox.show(&paths::roblox_directory());
    sandbox.show(&runner_files(
        &resolved(rosemary),
        &[&resolved(&home), &resolved(&glib::user_data_dir())],
    ));
    sandbox.show(rosemary);
    sandbox.share(prefix_directory);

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
}
