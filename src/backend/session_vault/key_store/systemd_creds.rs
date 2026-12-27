use super::super::Key;
use super::super::vault::write_privately;
use super::key_from;
use anyhow::Context;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const PROGRAM: &str = "systemd-creds";
const NAME: &str = "--name=xylarblox-session";

pub fn load(key_file: &Path) -> anyhow::Result<Key> {
    let encrypted = fs::read(key_file)?;
    key_from(&converted("decrypt", &encrypted)?)
}

pub fn create(key_file: &Path, key: Key) -> anyhow::Result<Key> {
    let encrypted = converted("encrypt", &key)?;
    anyhow::ensure!(
        converted("decrypt", &encrypted)? == key,
        "systemd-creds gave back a different key"
    );
    write_privately(key_file, &encrypted)?;
    Ok(key)
}

fn converted(action: &str, input: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut process = Command::new(PROGRAM)
        .args(["--user", NAME, action, "-", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("systemd-creds is missing")?;
    process
        .stdin
        .take()
        .context("systemd-creds takes no input")?
        .write_all(input)?;
    let output = process.wait_with_output()?;
    anyhow::ensure!(
        output.status.success(),
        "systemd-creds: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a running systemd 256 or newer"]
    fn the_key_comes_back_and_is_not_saved_readable() {
        let folder = std::env::temp_dir().join(format!("xylarblox-key-{}", std::process::id()));
        let file = folder.join("key");
        let key = [9; 32];
        assert_eq!(create(&file, key).unwrap(), key);
        assert_eq!(load(&file).unwrap(), key);
        assert!(
            !fs::read(&file)
                .unwrap()
                .windows(8)
                .any(|bytes| bytes == [9; 8])
        );
        fs::remove_dir_all(&folder).unwrap();
    }
}
