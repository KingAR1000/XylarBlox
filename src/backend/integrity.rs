use super::download::{remove_directory_if_present, sha256_of_file};
use anyhow::ensure;
use sha2::{Digest, Sha256};
use std::ffi::CString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const RECEIPT: &str = ".xylarblox-integrity";
const PIN: &str = ".xylarblox-pinned";

fn digest(root: &Path, version: &str) -> anyhow::Result<String> {
    let mut hash = Sha256::new();
    hash.update(version.as_bytes());
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        let mut entries = fs::read_dir(&dir)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let relative = path.strip_prefix(root)?;
            if relative == Path::new(RECEIPT) || relative == Path::new(PIN) {
                continue;
            }
            hash.update(relative.as_os_str().as_bytes());
            hash.update([0]);
            let metadata = fs::symlink_metadata(&path)?;
            hash.update(metadata.permissions().mode().to_le_bytes());
            if metadata.is_symlink() {
                hash.update(fs::read_link(path)?.as_os_str().as_bytes());
                hash.update([0]);
            } else if metadata.is_dir() {
                pending.push(path);
            } else {
                ensure!(metadata.is_file(), "{}", path.display());
                hash.update(sha256_of_file(&path)?);
            }
        }
    }
    Ok(super::download::hexadecimal(&hash.finalize()))
}

pub fn pinned(root: &Path) -> bool {
    root.join(PIN).is_file()
}

pub fn intact(root: &Path, version: &str) -> bool {
    !root.is_symlink()
        && fs::read_to_string(root.join(RECEIPT))
            .is_ok_and(|saved| digest(root, version).is_ok_and(|actual| actual == saved))
}

pub fn publish(staging: &Path, destination: &Path, version: &str, pin: bool) -> anyhow::Result<()> {
    let receipt = digest(staging, version)?;
    std::fs::File::create_new(staging.join(RECEIPT))?;
    fs::write(staging.join(RECEIPT), receipt)?;
    if pin {
        std::fs::File::create_new(staging.join(PIN))?;
    }
    replace(staging, destination)
}

pub fn replace(staging: &Path, destination: &Path) -> anyhow::Result<()> {
    if !destination.try_exists()? {
        fs::rename(staging, destination)?;
        return Ok(());
    }
    ensure!(
        !destination.is_symlink() && destination.is_dir(),
        "{}",
        destination.display()
    );
    let old = CString::new(destination.as_os_str().as_bytes())?;
    let new = CString::new(staging.as_os_str().as_bytes())?;
    use nix::libc::{AT_FDCWD, RENAME_EXCHANGE, renameat2};
    if unsafe {
        renameat2(
            AT_FDCWD,
            new.as_ptr(),
            AT_FDCWD,
            old.as_ptr(),
            RENAME_EXCHANGE,
        )
    } != 0
    {
        return Err(std::io::Error::last_os_error().into());
    }
    if let Err(error) = remove_directory_if_present(staging) {
        eprintln!("{error:#}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_verified_replacement_changes_the_active_tree() {
        let root = std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str());
        let active = root.join("active");
        let stage = root.join("new");
        fs::create_dir_all(stage.join("lib")).unwrap();
        fs::write(stage.join("lib/file"), "hello").unwrap();
        std::os::unix::fs::symlink("lib/file", stage.join("link")).unwrap();
        publish(&stage, &active, "2", false).unwrap();
        assert!(intact(&active, "2"));
        assert!(!intact(&active, "1"));
        assert!(!pinned(&active));
        assert!(publish(&stage, &active, "1", true).is_err());
        assert!(intact(&active, "2"));
        fs::write(active.join("lib/file"), "wrong").unwrap();
        assert!(!intact(&active, "2"));
        fs::create_dir(&stage).unwrap();
        fs::write(stage.join("bin"), "working").unwrap();
        publish(&stage, &active, "1", true).unwrap();
        assert!(pinned(&active));
        assert!(intact(&active, "1"));
        fs::remove_file(active.join("bin")).unwrap();
        assert!(!intact(&active, "1"));
        fs::remove_dir_all(root).unwrap();
    }
}
