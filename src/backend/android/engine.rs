use super::release::{Component, Release};
use crate::backend::background::Progress;
use crate::backend::download::{
    checksum_listed_for, download_file_and_hash, remove_directory_if_present,
    remove_unfinished_downloads,
};
use crate::backend::req_agent::{get_json, get_text};
use crate::backend::{integrity, paths, updater::version::Version};
use crate::localization::{tr, tr_format};
use crate::utils::is_executable_file;
use anyhow::{Context, ensure};
use serde::Deserialize;
use std::env::consts::ARCH;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const REPOSITORY: &str = "XylarBloxHQ/XylarBlox-Android";
const PROGRAM: &str = "usr/bin/xylarblox-android";
const RECORD: &str = "xylarblox-engine.toml";
const CHECKSUMS_NAME: &str = "SHA256SUMS";
const ARCHIVE_EXTENSION: &str = ".AppImage";
const EXTRACT_ARGUMENT: &str = "--appimage-extract";
const EXTRACTED_DIRECTORY: &str = "squashfs-root";

fn release_api() -> String {
    format!("https://api.github.com/repos/{REPOSITORY}/releases/latest")
}

fn executable_in(root: &Path) -> bool {
    let path = root.join(PROGRAM);
    !path.is_symlink() && is_executable_file(&path)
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
    pub version: String,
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
        record: paths::android_directory().join(RECORD),
        is_complete: || executable_in(&directory()),
        newest: || release_in(get_json(&release_api())?, ARCH),
        install,
    }
}

pub fn directory() -> PathBuf {
    paths::android_directory().join("engine")
}

pub fn local_directory() -> Option<PathBuf> {
    std::env::var_os("XYLARBLOX_ANDROID_LOCAL_ENGINE").map(PathBuf::from)
}

pub fn local_version(root: &Path) -> anyhow::Result<String> {
    ensure!(
        root.is_absolute() && is_executable_file(&root.join("xylarblox-android")),
        "XYLARBLOX_ANDROID_LOCAL_ENGINE/xylarblox-android"
    );
    super::release::recorded_version(&root.join(RECORD))
        .filter(|version| !version.trim().is_empty())
        .context("XYLARBLOX_ANDROID_LOCAL_ENGINE/xylarblox-engine.toml")
}

pub fn local_gamemode_guard(root: &Path, version: &str) -> bool {
    #[derive(Deserialize)]
    struct LocalEngine {
        version: String,
        gamemode_guard: bool,
    }

    fs::read_to_string(root.join(RECORD))
        .ok()
        .and_then(|record| toml::from_str::<LocalEngine>(&record).ok())
        .is_some_and(|build| build.version == version && build.gamemode_guard)
}

pub fn program() -> PathBuf {
    local_directory().map_or_else(
        || directory().join(PROGRAM),
        |root| root.join("xylarblox-android"),
    )
}

fn release_in(release: GithubRelease, architecture: &str) -> anyhow::Result<EngineRelease> {
    let tag = &release.tag_name;
    let version = tag.strip_prefix('v').unwrap_or_default();
    ensure!(
        version.split('.').count() == 3
            && version
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())),
        "Invalid XylarBlox Android release tag {tag:?}"
    );
    ensure!(
        matches!(architecture, "x86_64" | "aarch64"),
        "Unsupported Android architecture {architecture}"
    );
    let asset_url = |name: &str| -> anyhow::Result<String> {
        let expected = format!("https://github.com/{REPOSITORY}/releases/download/{tag}/{name}");
        let mut matches = release.assets.iter().filter(|asset| asset.name == name);
        let asset = matches
            .next()
            .with_context(|| format!("Missing {name} in {REPOSITORY} {tag}"))?;
        ensure!(
            matches.next().is_none() && asset.browser_download_url == expected,
            "Invalid release asset {name}"
        );
        Ok(expected)
    };
    let archive_name = format!("XylarBlox-Android-{version}-{architecture}{ARCHIVE_EXTENSION}");
    Ok(EngineRelease {
        archive_url: asset_url(&archive_name)?,
        archive_name,
        checksums_url: asset_url(CHECKSUMS_NAME)?,
        version: version.to_owned(),
    })
}

pub fn releases() -> anyhow::Result<Vec<EngineRelease>> {
    #[derive(Deserialize)]
    struct Published {
        draft: bool,
        prerelease: bool,
        #[serde(flatten)]
        release: GithubRelease,
    }
    let rows: Vec<Published> = get_json(&format!(
        "https://api.github.com/repos/{REPOSITORY}/releases?per_page=30"
    ))?;
    let mut releases: Vec<_> = rows
        .into_iter()
        .filter(|row| !row.draft && !row.prerelease)
        .filter_map(|row| release_in(row.release, ARCH).ok())
        .collect();
    releases.sort_by_cached_key(|r| std::cmp::Reverse(Version::parse(&r.version)));
    Ok(releases)
}

pub fn recorded() -> Option<String> {
    super::release::recorded_version(&component().record)
}

pub fn fixed() -> bool {
    integrity::pinned(&directory()) && component().installed_version().is_some()
}

pub fn choose(release: &EngineRelease, progress: &Progress, pin: bool) -> anyhow::Result<()> {
    let record = component().record;
    fs::create_dir_all(paths::android_directory())?;
    let temp = record.with_extension("toml.new");
    fs::write(&temp, format!("version = {:?}\n", release.version))?;
    install_version(release, progress, pin)?;
    fs::rename(temp, &record)?;
    crate::backend::roblox::forget_confirmation(&record);
    Ok(())
}

fn install(release: &EngineRelease, progress: &Progress) -> anyhow::Result<()> {
    install_version(release, progress, false)
}

fn install_version(release: &EngineRelease, progress: &Progress, pin: bool) -> anyhow::Result<()> {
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
        unpack(&archive, &release.version, pin)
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

fn unpack(archive: &Path, version: &str, pin: bool) -> anyhow::Result<()> {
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
    ensure!(
        executable_in(&contents),
        "{PROGRAM} is missing from the Android runtime."
    );
    integrity::publish(&contents, &directory(), version, pin)?;
    remove_directory_if_present(&unpacking)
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
        let record = root.join(RECORD);
        fs::write(&record, r#"version = "0.54.5-local""#).unwrap();
        assert!(local_version(&root).is_err());
        fs::set_permissions(&binary, Permissions::from_mode(0o700)).unwrap();
        assert_eq!(local_version(&root).unwrap(), "0.54.5-local");
        assert!(!local_gamemode_guard(&root, "0.54.5-local"));
        fs::write(&record, "version = '0.54.5-local'\ngamemode_guard = true\n").unwrap();
        assert!(local_gamemode_guard(&root, "0.54.5-local"));
        assert!(!local_gamemode_guard(&root, "0.54.5"));
        fs::write(&record, r#"version = " ""#).unwrap();
        assert!(local_version(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    const X86: &str = "XylarBlox-Android-0.54.5-x86_64.AppImage";
    const ARM: &str = "XylarBlox-Android-0.54.5-aarch64.AppImage";

    fn release(names: &[&str]) -> GithubRelease {
        GithubRelease {
            tag_name: "v0.54.5".to_owned(),
            assets: names.iter().map(|name| GithubAsset {
                name: (*name).to_owned(),
                browser_download_url: format!("https://github.com/XylarBloxHQ/XylarBlox-Android/releases/download/v0.54.5/{name}"),
            }).collect(),
        }
    }

    #[test]
    fn only_the_official_tagged_build_for_this_cpu_is_selected() {
        assert_eq!(
            release_api(),
            "https://api.github.com/repos/XylarBloxHQ/XylarBlox-Android/releases/latest"
        );
        let names = [
            ARM,
            "XylarBlox-Android-0.54.5-x86_64.AppImage.zsync",
            X86,
            CHECKSUMS_NAME,
        ];
        for (cpu, file) in [("aarch64", ARM), ("x86_64", X86)] {
            let found = release_in(release(&names), cpu).unwrap();
            assert_eq!(found.version, "0.54.5");
            assert_eq!(found.archive_name, file);
            assert!(found.archive_url.ends_with(file));
            assert!(found.checksums_url.ends_with("/v0.54.5/SHA256SUMS"));
        }
        assert!(release_in(release(&names), "riscv64").is_err());
        assert!(release_in(release(&names[..3]), "x86_64").is_err());
        assert!(release_in(release(&[X86, X86, CHECKSUMS_NAME]), "x86_64").is_err());
    }

    #[test]
    fn assets_must_match_the_repository_tag_and_filename() {
        for tag in [
            "v",
            "v..",
            "0.54.5",
            "v0.54.5-beta",
            "v../0.54.5",
            "v0.54.6",
        ] {
            let mut data = release(&[X86, CHECKSUMS_NAME]);
            data.tag_name = tag.to_owned();
            assert!(release_in(data, "x86_64").is_err());
        }
        for index in 0..2 {
            for (from, to) in [
                ("https:", "http:"),
                ("XylarBloxHQ", "different"),
                ("v0.54.5", "v0.54.6"),
                ("github.com", "github.com.example.org"),
            ] {
                let mut data = release(&[X86, CHECKSUMS_NAME]);
                let url = &mut data.assets[index].browser_download_url;
                *url = url.replace(from, to);
                assert!(release_in(data, "x86_64").is_err());
            }
        }
        assert!(
            release_in(
                release(&["../game-x86_64.AppImage", CHECKSUMS_NAME]),
                "x86_64"
            )
            .is_err()
        );
        assert!(ensure_same("wrong", "expected").is_err());
    }

    #[test]
    fn extracted_runtime_requires_a_real_executable() {
        let root = std::env::temp_dir().join(format!("xylarblox-engine-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join("usr/bin")).unwrap();
        let executable = root.join(PROGRAM);
        let other = root.join("other");
        fs::write(&other, []).unwrap();
        fs::set_permissions(&other, Permissions::from_mode(0o755)).unwrap();
        assert!(!executable_in(&root));
        std::os::unix::fs::symlink(&other, &executable).unwrap();
        assert!(!executable_in(&root));
        fs::remove_file(&executable).unwrap();
        fs::rename(&other, &executable).unwrap();
        assert!(executable_in(&root));
        fs::remove_dir_all(root).unwrap();
    }
}
