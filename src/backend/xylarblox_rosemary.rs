mod release;

use super::background::{Progress, run_quietly};
use super::download::{
    checksum_listed_for, download_file_and_hash, remove_directory_if_present,
    remove_unfinished_downloads,
};
use super::integrity;
use super::paths;
use super::req_agent::get_text;
use super::updater::version::Version;
use crate::localization::{tr, tr_format};
use crate::state::AppState;
use crate::utils::is_executable_file;
use anyhow::{Context, bail, ensure};
use flate2::read::GzDecoder;
pub(super) use release::{RosemaryRelease, releases};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

const SUPPORTED_ARCHITECTURES: [&str; 2] = ["x86_64", "aarch64"];
const ZSTD_EXTENSION: &str = "zst";
const COMPILED_ON_THIS_COMPUTER: &str = "/usr/libexec/xylarblox/rosemary";
const EXECUTABLE_INSIDE_ARCHIVE: &str = "Rosemary/bin/rosemary";

enum Lookup {
    NotFinished,
    Finished(Option<RosemaryRelease>),
}

static LOOKUP: Mutex<Lookup> = Mutex::new(Lookup::NotFinished);

struct Archive<'a> {
    version: &'a str,
    name: &'a str,
    url: &'a str,
    sha256: &'a str,
}

pub fn is_compiled_on_this_computer() -> bool {
    is_executable_file(Path::new(COMPILED_ON_THIS_COMPUTER))
}

pub fn executable() -> PathBuf {
    if is_compiled_on_this_computer() {
        return PathBuf::from(COMPILED_ON_THIS_COMPUTER);
    }
    paths::xylarblox_rosemary_directory(&installed_version().unwrap_or_default())
        .join(EXECUTABLE_INSIDE_ARCHIVE)
}

pub fn installed_version() -> Option<String> {
    latest_directory(true)
}

pub fn recorded_version() -> Option<String> {
    latest_directory(false)
}

fn latest_directory(require_executable: bool) -> Option<String> {
    fs::read_dir(paths::xylarblox_rosemary_versions_directory())
        .ok()?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| {
            !require_executable || entry.path().join(EXECUTABLE_INSIDE_ARCHIVE).is_file()
        })
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            Some((Version::parse(&name)?, name))
        })
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, name)| name)
}

pub fn fixed() -> bool {
    installed_version().is_some_and(|v| integrity::pinned(&paths::xylarblox_rosemary_directory(&v)))
}

pub fn install(progress: &Progress) -> anyhow::Result<()> {
    ensure!(
        SUPPORTED_ARCHITECTURES.contains(&std::env::consts::ARCH),
        "XylarBlox's Rosemary is only built for {} computers. \
         Install Rosemary yourself or with Butter instead.",
        SUPPORTED_ARCHITECTURES.join(" and ")
    );
    progress.step(tr("Looking up the newest Rosemary"));
    let latest =
        release::newest()?.context("No XylarBlox build of Rosemary has been released yet.")?;
    update(&latest, progress)
}

pub fn look_for_update(state: &AppState) {
    if is_compiled_on_this_computer() || fixed() {
        return;
    }
    let Some(installed) = installed_version() else {
        return;
    };

    let state = state.clone();
    run_quietly(
        move || release::newest_after(&installed),
        move |newest| match newest {
            Ok(_) if fixed() => {
                remember(None);
                state.set_newer_xylarblox_rosemary("");
            }
            Ok(newest) => {
                state.set_newer_xylarblox_rosemary(
                    newest
                        .as_ref()
                        .map(|release| release.version.clone())
                        .unwrap_or_default(),
                );
                remember(newest);
            }
            Err(error) => {
                eprintln!("Couldn't check for a newer Rosemary: {error:#}");
                remember(None);
            }
        },
    );
}

fn lookup() -> MutexGuard<'static, Lookup> {
    LOOKUP.lock().unwrap_or_else(PoisonError::into_inner)
}

fn remember(newest: Option<RosemaryRelease>) {
    *lookup() = Lookup::Finished(newest);
}

pub fn available_update() -> Option<RosemaryRelease> {
    match &*lookup() {
        Lookup::Finished(newest) => newest.clone(),
        Lookup::NotFinished => None,
    }
}

pub fn update_before_launch(progress: &Progress) -> anyhow::Result<()> {
    if is_compiled_on_this_computer() || fixed() {
        return Ok(());
    }
    let Some(installed) = installed_version() else {
        return Ok(());
    };
    let is_still_looking = matches!(*lookup(), Lookup::NotFinished);
    let newest = if is_still_looking {
        release::newest_after(&installed)?
    } else {
        available_update()
    };
    match newest {
        Some(newest) if newest.version != installed => update(&newest, progress),
        _ => Ok(()),
    }
}

pub fn forget_installed_update(state: &AppState) {
    let newer = state.newer_xylarblox_rosemary();
    if !newer.is_empty() && installed_version().as_deref() == Some(newer.as_str()) {
        state.set_newer_xylarblox_rosemary("");
        remember(None);
    }
}

pub fn update(release: &RosemaryRelease, progress: &Progress) -> anyhow::Result<()> {
    install_version(release, progress, false)
}

pub fn install_version(
    release: &RosemaryRelease,
    progress: &Progress,
    pin: bool,
) -> anyhow::Result<()> {
    progress.step(format!(
        "Finding the checksum of Rosemary {}",
        release.version
    ));
    let checksums = get_text(&release.checksums_url)?;
    let sha256 = checksum_listed_for(&checksums, &release.archive_name).with_context(|| {
        format!(
            "Rosemary {}'s checksums don't list {}, so it wasn't installed.",
            release.version, release.archive_name
        )
    })?;

    install_archive(
        &Archive {
            version: &release.version,
            name: &release.archive_name,
            url: &release.archive_url,
            sha256: &sha256,
        },
        progress,
        pin,
    )?;
    remember(None);
    remove_versions_other_than(&release.version);
    Ok(())
}

fn remove_versions_other_than(kept_version: &str) {
    let Ok(entries) = fs::read_dir(paths::xylarblox_rosemary_versions_directory()) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let is_an_old_version = name
            .to_str()
            .is_some_and(|name| name != kept_version && Version::parse(name).is_some());
        if is_an_old_version && let Err(error) = remove_directory_if_present(&entry.path()) {
            eprintln!(
                "Couldn't remove the old Rosemary at {}: {error:#}",
                entry.path().display()
            );
        }
    }
}

fn install_archive(archive: &Archive, progress: &Progress, pin: bool) -> anyhow::Result<()> {
    let version = archive.version;

    let downloaded = paths::downloads_directory().join(archive.name);
    progress.step(tr_format!("Fetching Rosemary {version}", version = version));
    remove_unfinished_downloads(&paths::downloads_directory());
    let checksum = download_file_and_hash(archive.url, &downloaded, progress)?;
    if checksum != archive.sha256 {
        let _ = fs::remove_file(&downloaded);
        bail!(
            "The Rosemary download is damaged: its SHA-256 is {checksum}, but {} was expected.",
            archive.sha256
        );
    }

    progress.step(tr_format!(
        "Extracting Rosemary {version}",
        version = version
    ));
    let destination = paths::xylarblox_rosemary_directory(version);
    let unpacking = destination.with_file_name(format!(".{version}.unpacking"));
    remove_directory_if_present(&unpacking)?;
    fs::create_dir_all(&unpacking)?;
    let unpacked = unpack(&downloaded, &unpacking);
    let _ = fs::remove_file(&downloaded);
    unpacked?;
    integrity::publish(&unpacking, &destination, version, pin)?;

    Ok(())
}

fn unpack(archive: &Path, unpacking: &Path) -> anyhow::Result<()> {
    let mut tar = tar::Archive::new(decompressed(archive)?);
    tar.set_preserve_permissions(true);
    for entry in tar.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        let stayed_inside = entry
            .unpack_in(unpacking)
            .with_context(|| format!("Extracting {} failed", path.display()))?;
        ensure!(
            stayed_inside,
            "Skipped {}: its path leaves the archive.",
            path.display()
        );
    }

    ensure!(
        unpacking.join(EXECUTABLE_INSIDE_ARCHIVE).is_file(),
        "{EXECUTABLE_INSIDE_ARCHIVE} is missing from the Rosemary download."
    );
    Ok(())
}

fn decompressed(archive: &Path) -> anyhow::Result<Box<dyn Read>> {
    let file = File::open(archive)?;
    let is_zstd = archive
        .extension()
        .is_some_and(|extension| extension == ZSTD_EXTENSION);
    Ok(if is_zstd {
        Box::new(zstd::Decoder::new(file)?)
    } else {
        Box::new(GzDecoder::new(file))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::os::unix::fs::PermissionsExt;

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("xylarblox-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("unpacking")).unwrap();
            Self(root)
        }

        fn unpack(&self, archive_name: &str, contents: &[u8]) -> anyhow::Result<()> {
            let archive = self.0.join(archive_name);
            fs::write(&archive, contents).unwrap();
            unpack(&archive, &self.0.join("unpacking"))
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn tar_with(path: &str) -> Vec<u8> {
        let contents = b"rosemary";
        let mut header = tar::Header::new_gnu();
        header.as_old_mut().name[..path.len()].copy_from_slice(path.as_bytes());
        header.set_size(contents.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        let mut tar = tar::Builder::new(Vec::new());
        tar.append(&header, contents.as_slice()).unwrap();
        tar.into_inner().unwrap()
    }

    fn gzip(tar: &[u8]) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
        std::io::Write::write_all(&mut encoder, tar).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn an_update_found_by_the_window_reaches_the_launch() {
        let newest = RosemaryRelease {
            version: "v0.6.2-xbhq.9".to_owned(),
            archive_name: String::new(),
            archive_url: String::new(),
            checksums_url: String::new(),
        };
        remember(Some(newest.clone()));
        let seen_by_the_launch = std::thread::spawn(available_update).join().unwrap();
        remember(None);
        assert_eq!(seen_by_the_launch, Some(newest));
    }

    #[test]
    fn unpacks_both_archive_formats_and_keeps_them_executable() {
        let tar = tar_with(EXECUTABLE_INSIDE_ARCHIVE);
        for (archive_name, contents) in [
            ("rosemary.tar.zst", zstd::encode_all(&tar[..], 3).unwrap()),
            ("rosemary.tar.gz", gzip(&tar)),
        ] {
            let sandbox = Sandbox::new(archive_name);
            sandbox.unpack(archive_name, &contents).unwrap();
            let executable = sandbox.0.join("unpacking").join(EXECUTABLE_INSIDE_ARCHIVE);
            assert_eq!(fs::read(&executable).unwrap(), b"rosemary");
            let mode = executable.metadata().unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o755);
        }
    }

    #[test]
    fn refuses_archives_that_are_cut_short_escape_or_miss_rosemary() {
        let complete = zstd::encode_all(&tar_with(EXECUTABLE_INSIDE_ARCHIVE)[..], 3).unwrap();
        let cut_short = &complete[..complete.len() / 2];
        let escaping = zstd::encode_all(&tar_with("../escaped")[..], 3).unwrap();
        let without_rosemary = zstd::encode_all(&tar_with("Rosemary/README")[..], 3).unwrap();

        let sandbox = Sandbox::new("refused-rosemary");
        for contents in [cut_short, &escaping, &without_rosemary] {
            assert!(sandbox.unpack("rosemary.tar.zst", contents).is_err());
        }
        assert!(!sandbox.0.join("escaped").exists());
    }
}
