use super::release::{Component, Release};
use super::signature::ensure_signed_by_roblox;
use crate::backend::background::Progress;
use crate::backend::download::{
    download_file, remove_directory_if_present, remove_unfinished_downloads,
};
use crate::backend::req_agent::api_agent;
use crate::backend::{integrity, paths};
use crate::localization::tr_format;
use anyhow::{Context, ensure};
use std::env::consts::ARCH;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

const VERSIONS_URL: &str =
    "https://api.pureapk.com/m/v3/cms/app_version?hl=en-US&package_name=com.roblox.client";
const VERSIONS_HEADERS: [(&str, &str); 3] = [("x-cv", "3172501"), ("x-sv", "29"), ("x-gp", "1")];
const PROCESSORS_HEADER: &str = "x-abis";
const DOWNLOAD_HOSTS: [&str; 3] = ["pureapk.com", "apkpure.com", "winudf.com"];
const APK_MARKER: &[u8] = b"APKJ";
const BUNDLE_LETTER: u8 = b'X';
const URL_LENGTH_SIZE: usize = 2;
const URL_SCHEME: &str = "https://";
const URL_SYMBOLS: &[u8] = b"-@:%._+~#=?&/()";
const APK_NAME: &str = "base.apk";
const LIBRARIES_DIRECTORY: &str = "libraries";
const GAME_LIBRARY: &str = "libroblox.so";

#[derive(Debug, PartialEq, Eq)]
pub struct RobloxApk {
    version: String,
    url: String,
}

impl Release for RobloxApk {
    fn version(&self) -> &str {
        &self.version
    }
}

pub fn component() -> Component<RobloxApk> {
    Component {
        name: "Roblox for Android",
        record: paths::android_directory().join("roblox.toml"),
        is_complete: || apk().is_file() && libraries().join(GAME_LIBRARY).is_file(),
        newest,
        install,
    }
}

pub fn directory() -> PathBuf {
    paths::android_directory().join("roblox")
}

pub fn apk() -> PathBuf {
    directory().join(APK_NAME)
}

pub fn libraries() -> PathBuf {
    directory().join(LIBRARIES_DIRECTORY)
}

fn processor() -> &'static str {
    match ARCH {
        "aarch64" => "arm64-v8a",
        other => other,
    }
}

fn newest() -> anyhow::Result<RobloxApk> {
    let mut request = api_agent()
        .get(VERSIONS_URL)
        .header(PROCESSORS_HEADER, processor());
    for (name, value) in VERSIONS_HEADERS {
        request = request.header(name, value);
    }
    let versions = request
        .call()
        .and_then(|mut response| response.body_mut().read_to_vec())
        .context("Couldn't look up the newest Roblox for Android")?;
    newest_in(&versions).context("No Roblox for Android was offered for this computer.")
}

fn newest_in(versions: &[u8]) -> Option<RobloxApk> {
    let mut version = None;
    let mut at = 0;
    while at < versions.len() {
        if let Some(found) = version_at(versions, at) {
            at += found.len();
            version = Some(found);
        } else if let Some(url) = apk_url_at(versions, at).filter(|url| is_trusted(url)) {
            return Some(RobloxApk {
                version: version?.to_owned(),
                url: url.to_owned(),
            });
        } else {
            at += 1;
        }
    }
    None
}

fn version_at(bytes: &[u8], at: usize) -> Option<&str> {
    let belongs = |byte: &u8| byte.is_ascii_digit() || *byte == b'.';
    let is_inside_a_word =
        at > 0 && (belongs(&bytes[at - 1]) || bytes[at - 1].is_ascii_alphabetic());
    if is_inside_a_word || !bytes[at].is_ascii_digit() {
        return None;
    }
    let length = bytes[at..].iter().take_while(|byte| belongs(byte)).count();
    let version = std::str::from_utf8(&bytes[at..at + length]).ok()?;
    let is_followed_by_details = bytes.get(at + length) == Some(&b':');
    (is_followed_by_details && version.contains('.')).then_some(version)
}

fn apk_url_at(bytes: &[u8], at: usize) -> Option<&str> {
    let is_bundle = at > 0 && bytes[at - 1] == BUNDLE_LETTER;
    if is_bundle || !bytes[at..].starts_with(APK_MARKER) {
        return None;
    }
    let url = bytes.get(at + APK_MARKER.len() + URL_LENGTH_SIZE..)?;
    let length = url
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric() || URL_SYMBOLS.contains(byte))
        .count();
    std::str::from_utf8(&url[..length]).ok()
}

fn is_trusted(url: &str) -> bool {
    let Some(host) = url
        .strip_prefix(URL_SCHEME)
        .and_then(|rest| rest.split(['/', '?', '#']).next())
    else {
        return false;
    };
    DOWNLOAD_HOSTS.iter().any(|trusted| {
        host.strip_suffix(trusted)
            .is_some_and(|subdomain| subdomain.is_empty() || subdomain.ends_with('.'))
    })
}

pub fn repair(progress: &Progress) -> anyhow::Result<bool> {
    let record = component().record;
    let Some(version) = super::release::recorded_version(&record) else {
        return Ok(false);
    };
    if integrity::intact(&directory(), &version) {
        return Ok(false);
    }
    if !apk().is_symlink() && apk().is_file() && ensure_signed_by_roblox(&apk()).is_ok() {
        let temp = paths::android_directory().join(".roblox.repair");
        remove_directory_if_present(&temp)?;
        fs::create_dir_all(&temp)?;
        fs::hard_link(apk(), temp.join(APK_NAME))?;
        unpack_libraries(&temp.join(APK_NAME), &temp.join(LIBRARIES_DIRECTORY))?;
        integrity::publish(&temp, &directory(), &version, false)?;
    } else {
        let release = newest()?;
        component().bring_to(&release, None, progress)?;
    }
    Ok(true)
}

fn install(release: &RobloxApk, progress: &Progress) -> anyhow::Result<()> {
    progress.step(tr_format!(
        "Fetching Roblox for Android {version}",
        version = release.version
    ));
    remove_unfinished_downloads(&paths::downloads_directory());
    let unpacking = paths::android_directory().join(".roblox.unpacking");
    remove_directory_if_present(&unpacking)?;
    fs::create_dir_all(&unpacking)?;
    let downloaded = unpacking.join(APK_NAME);
    let installed = download_file(&release.url, &downloaded, progress).and_then(|()| {
        progress.step(tr_format!(
            "Setting up Roblox for Android {version}",
            version = release.version
        ));
        ensure_signed_by_roblox(&downloaded)
            .context("The Roblox download can't be trusted, so it wasn't installed")?;
        unpack_libraries(&downloaded, &unpacking.join(LIBRARIES_DIRECTORY))?;
        integrity::publish(&unpacking, &directory(), &release.version, false)
    });
    if installed.is_err() {
        let _ = fs::remove_dir_all(&unpacking);
    }
    installed
}

fn unpack_libraries(apk: &Path, destination: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(destination)?;
    let folder = format!("lib/{}/", processor());
    let mut archive = ZipArchive::new(File::open(apk)?)?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let path = entry.name()?.into_owned();
        let Some(name) = path
            .strip_prefix(&folder)
            .filter(|name| name.ends_with(".so") && !name.contains('/'))
        else {
            continue;
        };
        let mut library = File::create_new(destination.join(name))?;
        io::copy(&mut entry, &mut library).with_context(|| format!("Extracting {name} failed"))?;
    }
    ensure!(
        destination.join(GAME_LIBRARY).is_file(),
        "This Roblox download has nothing for {ARCH} computers."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn versions(entries: &[(&str, &str, &str)]) -> Vec<u8> {
        let mut bytes = b"\x0a\x06Roblox*\x05240862\x0a".to_vec();
        for (version, kind, url) in entries {
            bytes.extend(format!("{version}:(f450e842A33\x11").bytes());
            bytes.extend(kind.bytes());
            bytes.extend(b"J\x8a\x03");
            bytes.extend(url.bytes());
            bytes.extend(b"\x12\x00\n");
        }
        bytes
    }

    #[test]
    fn the_first_plain_apk_from_a_known_host_is_the_newest() {
        let url = "https://download.pureapk.com/b/APK/abc?_fn=Um9ibG94";
        let listed = versions(&[
            ("2.750.1", "XAPK", "https://download.pureapk.com/b/XAPK/a"),
            ("2.749.1427", "APK", "https://pureapk.com.example.org/b"),
            ("2.749.1425", "APK", url),
            ("2.748.1527", "APK", "https://download.pureapk.com/old"),
        ]);
        assert_eq!(
            newest_in(&listed),
            Some(RobloxApk {
                version: "2.749.1425".to_owned(),
                url: url.to_owned(),
            })
        );
        assert_eq!(newest_in(b"nothing here"), None);
    }

    #[test]
    fn only_the_hosts_of_the_store_are_trusted() {
        assert!(is_trusted("https://download.pureapk.com/a"));
        assert!(is_trusted("https://winudf.com/a"));
        for url in [
            "http://download.pureapk.com/a",
            "https://evilpureapk.com/a",
            "https://pureapk.com@example.org/a",
        ] {
            assert!(!is_trusted(url), "{url}");
        }
    }
}
