mod key_store;
mod sealed_file;
mod vault;

use super::background::run_quietly;
use super::download::remove_directory_if_present;
use super::{account, accounts, paths, prefix, web_window};
use crate::state::AppState;
use gtk::glib;
use gtk::prelude::*;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use vault::Vault;

pub const MEMORY_FOLDER: &str = "xylarblox-session";
const SEALED_FOLDER: &str = "session";
const SEALED_EXTENSION: &str = "sealed";
const WEB_WINDOW_FOLDER: &str = "web";

type Key = [u8; sealed_file::KEY_BYTES];

static KEY: Mutex<Option<Key>> = Mutex::new(None);
static SESSION_FILES: Mutex<SessionFiles> = Mutex::new(SessionFiles {
    roblox_uses: Vec::new(),
});

pub struct SessionFiles {
    roblox_uses: Vec<PathBuf>,
}

impl SessionFiles {
    fn are_free(&self, prefix_directory: &Path) -> bool {
        !self.roblox_uses.iter().any(|used| used == prefix_directory)
    }
}

pub fn session_files() -> MutexGuard<'static, SessionFiles> {
    SESSION_FILES
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

pub struct OpenSession {
    prefix_directory: PathBuf,
    key: Key,
}

impl OpenSession {
    pub fn close(self, stays_encrypted: bool) -> anyhow::Result<()> {
        let mut session_files = session_files();
        session_files
            .roblox_uses
            .retain(|used| *used != self.prefix_directory);
        let vault = vault_of(&self.prefix_directory);
        if stays_encrypted {
            vault.lock(&self.key)
        } else {
            vault.dissolve(&self.key)
        }
    }
}

pub fn initialize(state: &AppState) {
    if state.encrypt_session() {
        lock_quietly(state);
    }
    state.connect_notify_local(Some("encrypt-session"), |state, _| {
        if state.running() {
            return;
        }
        if state.encrypt_session() {
            lock_quietly(state);
        } else {
            dissolve_quietly(state);
        }
    });
}

pub fn open(state: &AppState) -> anyhow::Result<Option<OpenSession>> {
    match prefix::directory_for(&state.prefix()) {
        Some(prefix_directory) => open_in(state, &prefix_directory),
        None => Ok(None),
    }
}

pub fn open_in(state: &AppState, prefix_directory: &Path) -> anyhow::Result<Option<OpenSession>> {
    let vault = vault_of(prefix_directory);
    if !state.encrypt_session() {
        if vault.is_in_use() {
            vault.dissolve(&key()?)?;
        }
        return Ok(None);
    }
    let key = key()?;
    let mut session_files = session_files();
    vault.open_in_memory(&key)?;
    session_files.roblox_uses.push(prefix_directory.to_owned());
    Ok(Some(OpenSession {
        prefix_directory: prefix_directory.to_owned(),
        key,
    }))
}

pub fn is_signed_in(prefix_directory: &Path) -> bool {
    vault_of(prefix_directory).holds_a_sign_in()
}

pub fn saved_cookies(prefix_directory: &Path) -> Vec<String> {
    let known_key = *KEY.lock().unwrap_or_else(|error| error.into_inner());
    known_key
        .and_then(|key| vault_of(prefix_directory).saved_texts(&key).ok())
        .unwrap_or_default()
}

pub fn forget(prefix_directory: &Path) -> anyhow::Result<()> {
    vault_of(prefix_directory).forget()
}

pub fn web_window_folder(prefix_directory: Option<&Path>) -> PathBuf {
    memory_folder(prefix_directory).join(WEB_WINDOW_FOLDER)
}

fn lock_quietly(state: &AppState) {
    let session_directories = accounts::session_directories(state);
    let state = state.clone();
    run_quietly(
        move || {
            let key = key()?;
            let session_files = session_files();
            session_directories
                .iter()
                .filter(|directory| session_files.are_free(directory))
                .try_for_each(|directory| {
                    remove_directory_if_present(&web_window::data_directory(Some(directory)))?;
                    vault_of(directory).lock(&key)
                })
        },
        move |locked| {
            if let Err(error) = locked {
                state.report_error(&format!(
                    "Your Roblox sign-in couldn't be encrypted. Turn the option on again to retry: {error:#}"
                ));
                state.set_encrypt_session(false);
            }
            account::refresh(&state);
            state.notify("signed-in");
        },
    );
}

fn dissolve_quietly(state: &AppState) {
    let session_directories = accounts::session_directories(state);
    let state = state.clone();
    run_quietly(
        move || {
            let session_files = session_files();
            let vaults: Vec<Vault> = session_directories
                .iter()
                .filter(|directory| session_files.are_free(directory))
                .map(|directory| vault_of(directory))
                .filter(Vault::is_in_use)
                .collect();
            if vaults.is_empty() {
                return Ok(());
            }
            let key = key()?;
            vaults.iter().try_for_each(|vault| vault.dissolve(&key))
        },
        move |dissolved| {
            if let Err(error) = dissolved {
                state.report_error(&format!(
                    "Your encrypted Roblox sign-in couldn't be unlocked. Unlock your keyring and try again, or use Sign out to start over: {error:#}"
                ));
            }
            account::refresh(&state);
        },
    );
}

fn key() -> anyhow::Result<Key> {
    let mut known_key = KEY.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(key) = *known_key {
        return Ok(key);
    }
    let key = key_store::load_or_create(&sealed_folder(), something_is_sealed(&sealed_folder()))?;
    *known_key = Some(key);
    Ok(key)
}

fn something_is_sealed(folder: &Path) -> bool {
    std::fs::read_dir(folder).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.path().extension() == Some(OsStr::new(SEALED_EXTENSION)))
    })
}

pub fn sealed_file(prefix_directory: &Path) -> PathBuf {
    sealed_folder()
        .join(web_window::data_name(Some(prefix_directory)))
        .with_extension(SEALED_EXTENSION)
}

fn vault_of(prefix_directory: &Path) -> Vault {
    Vault {
        prefix_directory: prefix_directory.to_owned(),
        sealed_file: sealed_file(prefix_directory),
        memory_folder: memory_folder(Some(prefix_directory)),
    }
}

fn sealed_folder() -> PathBuf {
    paths::xylarblox_data_directory().join(SEALED_FOLDER)
}

fn memory_folder(prefix_directory: Option<&Path>) -> PathBuf {
    glib::user_runtime_dir()
        .join(MEMORY_FOLDER)
        .join(web_window::data_name(prefix_directory))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_roblox_uses_is_not_free() {
        let files = SessionFiles {
            roblox_uses: vec![PathBuf::from("/prefix")],
        };
        assert!(!files.are_free(Path::new("/prefix")));
        assert!(files.are_free(Path::new("/other-account")));
    }
}
