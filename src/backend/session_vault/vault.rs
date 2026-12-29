use super::Key;
use super::sealed_file::{self, SavedFile};
use crate::backend::account::{self, COOKIES_INSIDE_USER, USERS_INSIDE_PREFIX};
use crate::backend::download::remove_directory_if_present;
use anyhow::Context;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, symlink};
use std::path::{Path, PathBuf};

const FOLDER_ONLY_FOR_THE_OWNER: u32 = 0o700;
const FILE_ONLY_FOR_THE_OWNER: u32 = 0o600;

pub struct Vault {
    pub prefix_directory: PathBuf,
    pub sealed_file: PathBuf,
    pub memory_folder: PathBuf,
}

impl Vault {
    pub fn lock(&self, key: &Key) -> anyhow::Result<()> {
        let files = self.readable_files()?;
        if !files.is_empty() {
            let holds_a_sign_in = files
                .iter()
                .any(|file| account::holds_session(&String::from_utf8_lossy(&file.contents)));
            let was_opened_here = self.memory_folder.exists();
            if holds_a_sign_in || was_opened_here || !self.holds_a_sign_in() {
                let document = sealed_file::sealed(&files, holds_a_sign_in, key)?;
                write_privately(&self.sealed_file, &document)?;
            }
        }
        self.remove_readable_files()
    }

    pub fn open_in_memory(&self, key: &Key) -> anyhow::Result<()> {
        self.lock(key)?;
        let files = self.sealed_files(key)?;
        for user in self.users_with(&files) {
            create_private_folder(&self.memory_folder.join(&user))?;
            let cookies = self.cookies_of(&user);
            if let Some(library) = cookies.parent() {
                fs::create_dir_all(library)?;
            }
            symlink(self.memory_folder.join(&user), cookies)?;
        }
        for file in files {
            write_privately(
                &self.memory_folder.join(&file.user).join(&file.name),
                &file.contents,
            )?;
        }
        Ok(())
    }

    pub fn dissolve(&self, key: &Key) -> anyhow::Result<()> {
        self.lock(key)?;
        for file in self.sealed_files(key)? {
            let cookies = self.cookies_of(&file.user);
            create_private_folder(&cookies)?;
            write_privately(&cookies.join(&file.name), &file.contents)?;
        }
        remove_file_if_present(&self.sealed_file)?;
        Ok(())
    }

    pub fn forget(&self) -> anyhow::Result<()> {
        remove_file_if_present(&self.sealed_file)?;
        Ok(())
    }

    pub fn is_in_use(&self) -> bool {
        self.sealed_file.exists() || self.memory_folder.exists()
    }

    pub fn holds_a_sign_in(&self) -> bool {
        fs::read(&self.sealed_file).is_ok_and(|document| sealed_file::holds_a_sign_in(&document))
    }

    pub fn saved_texts(&self, key: &Key) -> anyhow::Result<Vec<String>> {
        Ok(self
            .sealed_files(key)?
            .into_iter()
            .map(|file| String::from_utf8_lossy(&file.contents).into_owned())
            .collect())
    }

    fn sealed_files(&self, key: &Key) -> anyhow::Result<Vec<SavedFile>> {
        match fs::read(&self.sealed_file) {
            Ok(document) => sealed_file::unsealed(&document, key),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error).context("The encrypted session can't be read"),
        }
    }

    fn readable_files(&self) -> anyhow::Result<Vec<SavedFile>> {
        let mut files = Vec::new();
        for user in self.users() {
            let Ok(entries) = fs::read_dir(self.cookies_of(&user)) else {
                continue;
            };
            for entry in entries {
                let path = entry?.path();
                let name = path.file_name().and_then(|name| name.to_str());
                if let Some(name) = name.filter(|_| path.is_file()) {
                    files.push(SavedFile {
                        user: user.clone(),
                        name: name.to_owned(),
                        contents: fs::read(&path)?,
                    });
                }
            }
        }
        Ok(files)
    }

    fn remove_readable_files(&self) -> anyhow::Result<()> {
        for user in self.users() {
            let cookies = self.cookies_of(&user);
            if cookies.is_symlink() {
                fs::remove_file(&cookies)?;
            } else {
                remove_directory_if_present(&cookies)?;
            }
        }
        remove_directory_if_present(&self.memory_folder)
    }

    fn users_with(&self, files: &[SavedFile]) -> Vec<String> {
        let mut users: Vec<String> = self
            .users()
            .into_iter()
            .filter(|user| {
                self.cookies_of(user)
                    .parent()
                    .is_some_and(|library| library.is_dir())
            })
            .chain(files.iter().map(|file| file.user.clone()))
            .collect();
        users.sort();
        users.dedup();
        users
    }

    fn users(&self) -> Vec<String> {
        fs::read_dir(self.prefix_directory.join(USERS_INSIDE_PREFIX))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|user| user.file_name().into_string().ok())
            .collect()
    }

    fn cookies_of(&self, user: &str) -> PathBuf {
        self.prefix_directory
            .join(USERS_INSIDE_PREFIX)
            .join(user)
            .join(COOKIES_INSIDE_USER)
    }
}

pub fn write_privately(path: &Path, contents: &[u8]) -> anyhow::Result<()> {
    if let Some(folder) = path.parent() {
        create_private_folder(folder)?;
    }
    let mut unfinished = path.as_os_str().to_owned();
    unfinished.push(".new");
    let unfinished = PathBuf::from(unfinished);
    remove_file_if_present(&unfinished)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(FILE_ONLY_FOR_THE_OWNER)
        .open(&unfinished)?;
    file.write_all(contents)?;
    file.sync_all()?;
    fs::rename(&unfinished, path)?;
    Ok(())
}

pub fn create_private_folder(folder: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(FOLDER_ONLY_FOR_THE_OWNER)
        .create(folder)
}

pub fn remove_file_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const KEY: Key = [7; sealed_file::KEY_BYTES];
    const PLAYER: &str = "com.roblox.RobloxPlayer.cookies.tsv";
    const SESSION: &str = ".ROBLOSECURITY\tsecret\t.roblox.com\t/\t1\t99\n";

    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("xylarblox-vault-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            Self(folder)
        }

        fn vault(&self) -> Vault {
            Vault {
                prefix_directory: self.0.join("prefix"),
                sealed_file: self.0.join("session/one.sealed"),
                memory_folder: self.0.join("memory"),
            }
        }

        fn signed_in(name: &str) -> Self {
            let place = Self::new(name);
            let cookies = place.vault().cookies_of("someone");
            fs::create_dir_all(&cookies).unwrap();
            fs::write(cookies.join(PLAYER), SESSION).unwrap();
            place
        }

        fn player_file(&self) -> PathBuf {
            self.vault().cookies_of("someone").join(PLAYER)
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_locked_session_is_only_on_disk_encrypted() {
        let place = Place::signed_in("locked");
        let vault = place.vault();
        vault.lock(&KEY).unwrap();

        assert!(!place.player_file().exists());
        assert!(!vault.cookies_of("someone").exists());
        assert!(vault.holds_a_sign_in());
        assert_eq!(vault.saved_texts(&KEY).unwrap(), [SESSION]);
        let mode = fs::metadata(&vault.sealed_file)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, FILE_ONLY_FOR_THE_OWNER);
    }

    #[test]
    fn roblox_reads_and_changes_the_session_in_memory() {
        let place = Place::signed_in("open");
        let vault = place.vault();
        vault.open_in_memory(&KEY).unwrap();

        assert!(vault.cookies_of("someone").is_symlink());
        assert_eq!(fs::read_to_string(place.player_file()).unwrap(), SESSION);
        fs::write(place.player_file(), "newer").unwrap();
        vault.lock(&KEY).unwrap();

        assert_eq!(vault.saved_texts(&KEY).unwrap(), ["newer"]);
        assert!(!vault.holds_a_sign_in());
        assert!(!vault.memory_folder.exists());
    }

    #[test]
    fn roblox_started_by_something_else_cannot_erase_the_sign_in() {
        let place = Place::signed_in("stray");
        let vault = place.vault();
        vault.lock(&KEY).unwrap();
        fs::create_dir_all(vault.cookies_of("someone")).unwrap();
        fs::write(place.player_file(), "signed out").unwrap();

        vault.open_in_memory(&KEY).unwrap();
        assert_eq!(fs::read_to_string(place.player_file()).unwrap(), SESSION);
        vault.lock(&KEY).unwrap();
        assert!(vault.holds_a_sign_in());
    }

    #[test]
    fn a_restart_while_playing_keeps_the_last_saved_session() {
        let place = Place::signed_in("restart");
        let vault = place.vault();
        vault.open_in_memory(&KEY).unwrap();
        fs::remove_dir_all(&vault.memory_folder).unwrap();

        vault.open_in_memory(&KEY).unwrap();
        assert_eq!(fs::read_to_string(place.player_file()).unwrap(), SESSION);
    }

    #[test]
    fn a_first_sign_in_is_locked_afterwards() {
        let place = Place::new("first");
        let vault = place.vault();
        vault.open_in_memory(&KEY).unwrap();
        assert!(!vault.holds_a_sign_in());
        fs::create_dir_all(vault.cookies_of("someone")).unwrap();
        fs::write(place.player_file(), SESSION).unwrap();
        vault.lock(&KEY).unwrap();
        assert!(vault.holds_a_sign_in());
        assert!(!place.player_file().exists());
    }

    #[test]
    fn turning_encryption_off_puts_the_session_back() {
        let place = Place::signed_in("dissolved");
        let vault = place.vault();
        vault.open_in_memory(&KEY).unwrap();
        vault.dissolve(&KEY).unwrap();

        assert!(!vault.cookies_of("someone").is_symlink());
        assert_eq!(fs::read_to_string(place.player_file()).unwrap(), SESSION);
        assert!(!vault.is_in_use());
    }

    #[test]
    fn the_wrong_key_changes_nothing() {
        let place = Place::signed_in("wrong");
        let vault = place.vault();
        vault.lock(&KEY).unwrap();
        assert!(vault.open_in_memory(&[8; sealed_file::KEY_BYTES]).is_err());
        assert_eq!(vault.saved_texts(&KEY).unwrap(), [SESSION]);
    }
}
