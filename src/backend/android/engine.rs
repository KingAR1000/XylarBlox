use super::compat;
use super::release::{Component, Release};
use crate::backend::background::Progress;
use crate::backend::download::{
    checksum_listed_for, download_file_and_hash, remove_directory_if_present,
    remove_unfinished_downloads, replace_directory,
};
use crate::backend::paths;
use crate::backend::req_agent::{get_json, get_text};
use crate::localization::{tr, tr_format};
use crate::utils::is_executable_file;
use anyhow::{Context, ensure};
use serde::Deserialize;
use std::env::consts::ARCH;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const RELEASE_API: Option<&str> = option_env!("XYLARBLOX_ANDROID_RELEASE_API");
const NATIVE: bool = RELEASE_API.is_some();
const CHECKSUMS_NAME: &str = "SHA256SUMS";
const ARCHIVE_EXTENSION: &str = ".AppImage";
const EXTRACT_ARGUMENT: &str = "--appimage-extract";
const EXTRACTED_DIRECTORY: &str = "squashfs-root";

fn executable(native: bool) -> &'static str {
    if native {
        "usr/bin/xylarblox-android"
    } else {
        compat::PROGRAM
    }
}

fn https_url(url: &str) -> anyhow::Result<&str> {
    let parsed = url.parse::<ureq::http::Uri>()?;
    ensure!(
        parsed.scheme_str() == Some("https") && parsed.host().is_some(),
        "XYLARBLOX_ANDROID_RELEASE_API (HTTPS)"
    );
    Ok(url)
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

pub struct EngineRelease {
    version: String,
    archive_name: String,
    archive_url: String,
    checksums_url: String,
}

impl Release for EngineRelease {
    fn version(&self) -> &str {
        &self.version
    }
}

pub fn component() -> Component<EngineRelease> {
    Component {
        name: "Android runtime",
        record: paths::android_directory().join(if NATIVE {
            "xylarblox-engine.toml"
        } else {
            "engine.toml"
        }),
        is_complete: || is_executable_file(&directory().join(executable(NATIVE))),
        newest: || {
            release_in(
                get_json(https_url(RELEASE_API.unwrap_or(compat::RELEASE_API))?)?,
                ARCH,
                NATIVE,
            )
        },
        install,
    }
}

pub fn directory() -> PathBuf {
    paths::android_directory().join("engine")
}

pub fn local_directory() -> Option<PathBuf> {
    std::env::var_os("XYLARBLOX_ANDROID_LOCAL_ENGINE").map(PathBuf::from)
}

pub fn native() -> bool {
    NATIVE || local_directory().is_some()
}

pub fn local_version(root: &Path) -> anyhow::Result<String> {
    ensure!(
        root.is_absolute() && is_executable_file(&root.join("xylarblox-android")),
        "XYLARBLOX_ANDROID_LOCAL_ENGINE/xylarblox-android"
    );
    super::release::recorded_version(&root.join("xylarblox-engine.toml"))
        .filter(|version| !version.trim().is_empty())
        .context("XYLARBLOX_ANDROID_LOCAL_ENGINE/xylarblox-engine.toml")
}

pub fn program() -> PathBuf {
    local_directory().map_or_else(
        || directory().join(executable(NATIVE)),
        |root| root.join("xylarblox-android"),
    )
}

fn release_in(
    release: GithubRelease,
    architecture: &str,
    native: bool,
) -> anyhow::Result<EngineRelease> {
    let version = release.tag_name.trim_start_matches('v').to_owned();
    let find = |is_wanted: &dyn Fn(&str) -> bool| {
        release.assets.iter().find(|asset| is_wanted(&asset.name))
    };
    let archive_ending = format!("-{architecture}{ARCHIVE_EXTENSION}");
    let archive = find(&|name| {
        name.ends_with(&archive_ending)
            && !name.contains(['/', '\\'])
            && (!native || name.starts_with("XylarBlox-Android-"))
    })
    .with_context(|| {
        format!("XylarBlox's Android engine {version} has no build for {architecture} computers.")
    })?;
    let checksums = find(&|name| name == CHECKSUMS_NAME).with_context(|| {
        format!("XylarBlox's Android engine {version} has no checksums, so it wasn't installed.")
    })?;
    Ok(EngineRelease {
        archive_name: archive.name.clone(),
        archive_url: https_url(&archive.browser_download_url)?.to_owned(),
        checksums_url: https_url(&checksums.browser_download_url)?.to_owned(),
        version,
    })
}

fn install(release: &EngineRelease, progress: &Progress) -> anyhow::Result<()> {
    let checksums = get_text(&release.checksums_url)?;
    let expected = checksum_listed_for(&checksums, &release.archive_name)
        .context("The checksums don't list the Android runtime, so it wasn't installed.")?;

    progress.step(tr_format!(
        "Fetching the Android runtime {version}",
        version = release.version
    ));
    let downloads = paths::downloads_directory();
    let archive = downloads.join(&release.archive_name);
    remove_unfinished_downloads(&downloads);
    let checksum = download_file_and_hash(&release.archive_url, &archive, progress)?;
    let installed = ensure_same(&checksum, &expected).and_then(|()| {
        progress.step(tr("Setting up the Android runtime"));
        unpack(&archive)
    });
    let _ = fs::remove_file(&archive);
    installed
}

fn ensure_same(checksum: &str, expected: &str) -> anyhow::Result<()> {
    ensure!(
        checksum == expected,
        "The Android runtime download is damaged: its SHA-256 is {checksum}, but {expected} was expected."
    );
    Ok(())
}

fn unpack(archive: &Path) -> anyhow::Result<()> {
    let unpacking = paths::android_directory().join(".engine.unpacking");
    remove_directory_if_present(&unpacking)?;
    fs::create_dir_all(&unpacking)?;
    fs::set_permissions(archive, Permissions::from_mode(0o700))?;
    let extracted = Command::new(archive)
        .arg(EXTRACT_ARGUMENT)
        .current_dir(&unpacking)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .context("The Android runtime couldn't be extracted")?;
    ensure!(
        extracted.success(),
        "The Android runtime couldn't be extracted."
    );
    let contents = unpacking.join(EXTRACTED_DIRECTORY);
    prepare_extracted(&contents, NATIVE)?;
    replace_directory(&contents, &directory())?;
    remove_directory_if_present(&unpacking)
}

fn prepare_extracted(contents: &Path, native: bool) -> anyhow::Result<()> {
    let program = executable(native);
    let path = contents.join(program);
    ensure!(
        is_executable_file(&path) && !(native && path.is_symlink()),
        "{program} is missing from the Android runtime."
    );
    if native {
        let alias = contents.join(compat::PROGRAM);
        if alias.is_symlink() || alias.exists() {
            fs::remove_file(alias)?;
        }
    }
    for program in compat::LAUNCHERS {
        let _ = fs::remove_file(contents.join(program));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_build_requires_an_absolute_directory_executable_and_version() {
        let root = std::env::temp_dir().join(format!("xylarblox-local-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        assert!(local_version(Path::new(".")).is_err());
        let binary = root.join("xylarblox-android");
        fs::write(&binary, []).unwrap();
        fs::set_permissions(&binary, Permissions::from_mode(0o600)).unwrap();
        let record = root.join("xylarblox-engine.toml");
        fs::write(&record, r#"version = "0.37.6-local""#).unwrap();
        assert!(local_version(&root).is_err());
        fs::set_permissions(&binary, Permissions::from_mode(0o700)).unwrap();
        assert_eq!(local_version(&root).unwrap(), "0.37.6-local");
        fs::write(&record, r#"version = " ""#).unwrap();
        assert!(local_version(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    fn release(names: &[&str]) -> GithubRelease {
        GithubRelease {
            tag_name: "v0.37.6".to_owned(),
            assets: names
                .iter()
                .map(|name| GithubAsset {
                    name: (*name).to_owned(),
                    browser_download_url: format!("https://example.com/{name}"),
                })
                .collect(),
        }
    }

    #[test]
    fn picks_the_build_of_this_processor_and_needs_its_checksums() {
        let names = [
            "XylarBlox-Android-0.37.6-aarch64.AppImage",
            "XylarBlox-Android-0.37.6-x86_64.AppImage.zsync",
            "XylarBlox-Android-0.37.6-x86_64.AppImage",
            "SHA256SUMS",
        ];
        let found = release_in(release(&names), "x86_64", true).unwrap();
        assert_eq!(found.version, "0.37.6");
        assert_eq!(found.archive_name, names[2]);
        assert!(release_in(release(&names), "riscv64", true).is_err());
        assert!(release_in(release(&names[..3]), "x86_64", true).is_err());
    }

    #[test]
    fn native_and_legacy_downloads_are_distinct() {
        let names = ["engine-x86_64.AppImage", "SHA256SUMS"];
        assert!(release_in(release(&names), "x86_64", false).is_ok());
        assert!(release_in(release(&names), "x86_64", true).is_err());
        let mut insecure = release(&names);
        insecure.assets[1].browser_download_url = "http://example.org/SHA256SUMS".to_owned();
        assert!(release_in(insecure, "x86_64", false).is_err());
        let traversal = ["XylarBlox-Android-../../game-x86_64.AppImage", "SHA256SUMS"];
        assert!(release_in(release(&traversal), "x86_64", true).is_err());
        assert_eq!(https_url(compat::RELEASE_API).unwrap(), compat::RELEASE_API);
        assert!(https_url("https://example.org/releases/latest").is_ok());
        for url in ["", "http://example.org", "https://", "file:///local"] {
            assert!(https_url(url).is_err());
        }
    }

    #[test]
    fn branded_updates_require_the_native_binary_before_removing_the_alias() {
        let staging = std::env::temp_dir().join(format!("xylarblox-engine-{}", std::process::id()));
        fs::create_dir(&staging).unwrap();
        fs::create_dir_all(staging.join("usr/bin")).unwrap();
        let legacy = staging.join(executable(false));
        let native = staging.join(executable(true));
        fs::write(&legacy, []).unwrap();
        fs::set_permissions(&legacy, Permissions::from_mode(0o755)).unwrap();
        assert!(prepare_extracted(&staging, true).is_err());
        assert!(prepare_extracted(&staging, false).is_ok());
        fs::rename(&legacy, &native).unwrap();
        std::os::unix::fs::symlink(native.file_name().unwrap(), &legacy).unwrap();
        prepare_extracted(&staging, true).unwrap();
        assert!(is_executable_file(&native));
        assert!(!legacy.is_symlink());
        assert!(prepare_extracted(&staging, false).is_err());
        fs::remove_dir_all(staging).unwrap();
    }
}
