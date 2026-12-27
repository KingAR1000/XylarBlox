use crate::state::Client;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn executable_name(client: Client) -> &'static str {
    match client {
        Client::Player => "RobloxPlayerBeta.exe",
        Client::Studio => "RobloxStudioBeta.exe",
    }
}

pub fn client_running_as(executable: &str) -> Option<Client> {
    Client::ALL
        .into_iter()
        .find(|client| executable.eq_ignore_ascii_case(executable_name(*client)))
}

pub fn all_in(versions: &Path, client: Client) -> Vec<PathBuf> {
    let mut found: Vec<(SystemTime, PathBuf)> = fs::read_dir(versions)
        .into_iter()
        .flatten()
        .flatten()
        .map(|version| version.path().join(executable_name(client)))
        .filter(|executable| executable.is_file())
        .map(|executable| (installed_at(&executable), executable))
        .collect();
    found.sort_by(|first, second| second.cmp(first));
    found
        .into_iter()
        .map(|(_, executable)| executable)
        .collect()
}

pub fn preferred(executables: &[PathBuf], link_handler: Option<&Path>) -> Option<PathBuf> {
    let handles_links = |executable: &&PathBuf| {
        link_handler.is_some_and(|handler| {
            handler
                .as_os_str()
                .eq_ignore_ascii_case(executable.as_os_str())
        })
    };
    executables
        .iter()
        .find(handles_links)
        .or_else(|| executables.first())
        .cloned()
}

pub fn program_in(command: &str) -> Option<&str> {
    let command = command.trim();
    match command.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"').map(|(program, _)| program),
        None => command.split_whitespace().next(),
    }
}

fn installed_at(executable: &Path) -> SystemTime {
    executable
        .parent()
        .and_then(|version| fs::metadata(version).ok())
        .and_then(|metadata| metadata.created().or_else(|_| metadata.modified()).ok())
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_each_client_in_its_own_version_folder() {
        let root = std::env::temp_dir().join(format!("xylarblox-versions-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (version, file) in [
            ("version-player", "RobloxPlayerBeta.exe"),
            ("version-studio", "RobloxStudioBeta.exe"),
            ("version-unfinished", "RobloxPlayerLauncher.exe"),
        ] {
            fs::create_dir_all(root.join(version)).unwrap();
            fs::write(root.join(version).join(file), "").unwrap();
        }

        assert_eq!(
            all_in(&root, Client::Player),
            [root.join("version-player").join("RobloxPlayerBeta.exe")]
        );
        assert_eq!(
            all_in(&root, Client::Studio),
            [root.join("version-studio").join("RobloxStudioBeta.exe")]
        );
        assert!(all_in(&root.join("missing"), Client::Player).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_version_that_opens_links_wins_over_the_newest() {
        let newest = PathBuf::from("Versions/version-b/RobloxPlayerBeta.exe");
        let linked = PathBuf::from("Versions/version-a/RobloxPlayerBeta.exe");
        let found = [newest.clone(), linked.clone()];
        let other_launcher = Path::new("Bloxstrap/Bloxstrap.exe");
        let handler = PathBuf::from("versions/VERSION-A/RobloxPlayerBeta.exe");

        assert_eq!(preferred(&found, Some(&handler)), Some(linked));
        assert_eq!(
            preferred(&found, Some(other_launcher)),
            Some(newest.clone())
        );
        assert_eq!(preferred(&found, None), Some(newest));
        assert_eq!(preferred(&[], None), None);
    }

    #[test]
    fn reads_the_program_out_of_a_link_handler() {
        assert_eq!(
            program_in(r#""C:\Program Files\Roblox\RobloxPlayerBeta.exe" %1"#),
            Some(r"C:\Program Files\Roblox\RobloxPlayerBeta.exe")
        );
        assert_eq!(program_in(r"C:\Roblox\a.exe %1"), Some(r"C:\Roblox\a.exe"));
        assert_eq!(program_in(""), None);
    }

    #[test]
    fn only_the_exact_process_name_counts() {
        assert_eq!(
            client_running_as("robloxplayerbeta.EXE"),
            Some(Client::Player)
        );
        assert_eq!(
            client_running_as("RobloxStudioBeta.exe"),
            Some(Client::Studio)
        );
        assert_eq!(client_running_as("FakeRobloxPlayerBeta.exe"), None);
        assert_eq!(client_running_as("RobloxCrashHandler.exe"), None);
    }
}
