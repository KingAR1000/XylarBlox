use super::handlers::command_key;
use super::installations;
use super::process::priority_flag;
use super::process_tuning::PriorityClass;
use super::registry::{self, HKEY_CURRENT_USER};
use super::text::null_terminated;
use crate::state::Client;
use anyhow::Context;
use std::ffi::OsString;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::null_mut;
use windows_sys::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
};

const VERSIONS_DIRECTORY: &str = "Versions";
const MISSING_VERSION: &str = "not-installed";
const FOLDERS_WITH_PROGRAMS: [&str; 3] = ["LOCALAPPDATA", "ProgramFiles(x86)", "ProgramFiles"];

pub struct Release {
    pub version: String,
}

pub fn data_directory() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Roblox"))
}

pub fn executables(client: Client) -> Vec<PathBuf> {
    FOLDERS_WITH_PROGRAMS
        .iter()
        .filter_map(std::env::var_os)
        .flat_map(|folder| {
            let versions = PathBuf::from(folder)
                .join("Roblox")
                .join(VERSIONS_DIRECTORY);
            installations::all_in(&versions, client)
        })
        .collect()
}

pub fn executable(client: Client) -> Option<PathBuf> {
    installations::preferred(&executables(client), link_handler(client).as_deref())
}

pub fn start(
    client: Client,
    arguments: &[OsString],
    priority: PriorityClass,
) -> anyhow::Result<()> {
    let executable = executable(client)
        .with_context(|| format!("{} isn't installed anymore.", client.name()))?;
    let mut command = Command::new(&executable);
    if let Some(directory) = executable.parent() {
        command.current_dir(directory);
    }
    command
        .args(arguments)
        .creation_flags(priority_flag(priority))
        .spawn()
        .with_context(|| format!("Windows couldn't start {}", executable.display()))?;
    Ok(())
}

pub fn installed_version(client: Client) -> Option<String> {
    let executable = executable(client)?;
    file_version(&executable).or_else(|| installed_release(client).map(|release| release.version))
}

pub fn installed_release(client: Client) -> Option<Release> {
    let directory = executable(client)?;
    let version = directory.parent()?.file_name()?.to_str()?.to_owned();
    Some(Release { version })
}

pub fn app_path(client: Client) -> PathBuf {
    executable(client)
        .and_then(|executable| executable.parent().map(Path::to_owned))
        .unwrap_or_else(|| {
            data_directory()
                .unwrap_or_default()
                .join(VERSIONS_DIRECTORY)
                .join(MISSING_VERSION)
        })
}

fn link_handler(client: Client) -> Option<PathBuf> {
    let scheme = match client {
        Client::Player => "roblox-player",
        Client::Studio => "roblox-studio",
    };
    let command = registry::text(HKEY_CURRENT_USER, &command_key(scheme), "")?;
    installations::program_in(command.to_str()?).map(PathBuf::from)
}

pub fn file_version(executable: &Path) -> Option<String> {
    let path = null_terminated(executable);
    let whole_file = null_terminated("\\");
    unsafe {
        let size = GetFileVersionInfoSizeW(path.as_ptr(), null_mut());
        let mut information = vec![0_u64; (size as usize).div_ceil(8)];
        if size == 0
            || GetFileVersionInfoW(path.as_ptr(), 0, size, information.as_mut_ptr().cast()) == 0
        {
            return None;
        }
        let mut found = null_mut();
        let mut length = 0;
        if VerQueryValueW(
            information.as_ptr().cast(),
            whole_file.as_ptr(),
            &mut found,
            &mut length,
        ) == 0
            || (length as usize) < size_of::<VS_FIXEDFILEINFO>()
        {
            return None;
        }
        let fixed = &*found.cast::<VS_FIXEDFILEINFO>();
        let parts = [
            fixed.dwFileVersionMS >> 16,
            fixed.dwFileVersionMS & 0xFFFF,
            fixed.dwFileVersionLS >> 16,
            fixed.dwFileVersionLS & 0xFFFF,
        ];
        Some(parts.map(|part| part.to_string()).join("."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_written_in_a_program() {
        let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        let version = file_version(&windows.join("explorer.exe")).unwrap();
        assert_eq!(version.split('.').count(), 4);
        assert_ne!(version.split('.').next(), Some("0"));
        assert_eq!(file_version(&windows.join("missing.exe")), None);
    }
}
