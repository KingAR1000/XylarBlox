use crate::state::Client;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const CLOCKS_MAY_DIFFER_BY: Duration = Duration::from_secs(5);

pub fn newest_since(logs: &Path, client: Client, started_at: SystemTime) -> Option<PathBuf> {
    let earliest = started_at
        .checked_sub(CLOCKS_MAY_DIFFER_BY)
        .unwrap_or(SystemTime::UNIX_EPOCH);
    fs::read_dir(logs)
        .ok()?
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| belongs_to(name, client))
        })
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            let created = metadata.created().or_else(|_| metadata.modified()).ok()?;
            Some((created, entry.path()))
        })
        .filter(|(created, _)| *created >= earliest)
        .max()
        .map(|(_, log)| log)
}

fn belongs_to(file_name: &str, client: Client) -> bool {
    let client_part = match client {
        Client::Player => "_Player_",
        Client::Studio => "_Studio_",
    };
    file_name.ends_with(".log") && file_name.contains(client_part)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_log_of_the_client_that_just_started() {
        let logs = std::env::temp_dir().join(format!("xylarblox-logs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&logs);
        fs::create_dir_all(&logs).unwrap();
        let player = "0.702.0.7020923_20261227T185512Z_Player_1A2B3_last.log";
        for name in [
            player,
            "0.702.0.7020923_20261227T185512Z_Studio_1A2B3_last.log",
            "RobloxPlayerInstaller_1A2B3.log",
        ] {
            fs::write(logs.join(name), "").unwrap();
        }

        let now = SystemTime::now();
        assert_eq!(
            newest_since(&logs, Client::Player, now),
            Some(logs.join(player))
        );
        let later = now + Duration::from_secs(60);
        assert_eq!(newest_since(&logs, Client::Player, later), None);
        assert_eq!(newest_since(&logs.join("none"), Client::Player, now), None);
        fs::remove_dir_all(logs).unwrap();
    }
}
