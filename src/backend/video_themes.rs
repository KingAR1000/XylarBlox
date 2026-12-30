pub mod presets;

use super::{
    background::run_task,
    download::{TransferPart, hashed_download, sha256_of_file},
    paths::xylarblox_data_directory,
};
use crate::localization::tr;
use crate::state::{AppState, Theme};
use crate::theme::Wallpaper;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "webm", "mkv"];

pub fn follow(state: &AppState) {
    presets::load(state);
    state.follow_properties(
        &["theme", "video-theme-file", "video-preset"],
        show_chosen_video,
    );
    state.follow_properties(&["busy"], |state| {
        if !state.busy() && state.theme().wallpaper().is_some() && state.theme_video().is_empty() {
            show_chosen_video(state);
        }
    });
}

fn cached(wallpaper: &Wallpaper) -> PathBuf {
    xylarblox_data_directory()
        .join("video-themes")
        .join(wallpaper.filename)
}

fn show_chosen_video(state: &AppState) {
    let path = match state.theme() {
        Theme::OwnVideo => presets::selected_path(state)
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| state.video_theme_file()),
        theme => theme
            .wallpaper()
            .map(cached)
            .filter(|file| file.is_file())
            .map(|file| file.display().to_string())
            .unwrap_or_default(),
    };
    state.set_theme_video(path);
}

fn install(temp: &Path, destination: &Path, digest: &str, expected: &str) -> anyhow::Result<()> {
    anyhow::ensure!(digest == expected, "Video checksum mismatch");
    fs::rename(temp, destination)?;
    Ok(())
}

fn catalog() -> impl Iterator<Item = &'static Wallpaper> {
    Theme::ALL.iter().filter_map(|theme| theme.wallpaper())
}

fn right_size(path: &Path, wallpaper: &Wallpaper) -> bool {
    path.metadata()
        .is_ok_and(|info| info.is_file() && info.len() == wallpaper.bytes)
}

pub fn missing_bytes(retry: Option<&Wallpaper>) -> u64 {
    catalog()
        .filter(|w| retry == Some(*w) || !right_size(&cached(w), w))
        .map(|w| w.bytes)
        .sum()
}

fn verified(path: &Path, wallpaper: &Wallpaper) -> bool {
    right_size(path, wallpaper) && sha256_of_file(path).is_ok_and(|hash| hash == wallpaper.sha256)
}

fn queue(
    selected: &'static Wallpaper,
    all: bool,
    retry: bool,
    mut present: impl FnMut(&Wallpaper) -> bool,
) -> Vec<&'static Wallpaper> {
    let mut pending = Vec::new();
    if !all || retry || !present(selected) {
        pending.push(selected);
    }
    if all {
        pending.extend(catalog().filter(|w| *w != selected && !present(w)));
    }
    pending
}

pub fn fetch(state: &AppState, all: bool) {
    let theme = state.theme();
    let Some(selected) = theme.wallpaper().filter(|_| !state.busy()) else {
        return;
    };
    let retry = !state.video_theme_problem().is_empty();
    let label = if all {
        tr("Download All")
    } else {
        theme.label()
    }
    .to_owned();
    run_task(
        state,
        move |progress| {
            progress.step(label);
            let pending = queue(selected, all, retry, |w| verified(&cached(w), w));
            let total: u64 = pending.iter().map(|w| w.bytes).sum();
            if total == 0 {
                return Ok(());
            }
            progress.transferred(0, total);
            let mut offset = 0;
            for wallpaper in pending {
                progress.ensure_not_cancelled()?;
                let destination = cached(wallpaper);
                let temp = destination.with_extension("incoming");
                let part = TransferPart {
                    bytes: wallpaper.bytes,
                    offset,
                    total,
                };
                let result = hashed_download(&wallpaper.url(), &temp, progress, Some(part))
                    .and_then(|digest| {
                        progress.ensure_not_cancelled()?;
                        install(&temp, &destination, &digest, wallpaper.sha256)
                    });
                if result.is_err() {
                    let _ = fs::remove_file(&temp);
                }
                result?;
                offset += wallpaper.bytes;
            }
            Ok(())
        },
        move |state, ()| {
            if state.theme().wallpaper().is_some() {
                if retry && state.theme() == theme {
                    state.set_theme_video("");
                }
                show_chosen_video(state);
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_verified_video_replaces_the_cache() {
        let dir = std::env::temp_dir().join(format!("xb-video-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let temp = dir.join("new");
        let dest = dir.join("cached");
        fs::write(&temp, b"new").unwrap();
        fs::write(&dest, b"old").unwrap();
        assert!(install(&temp, &dest, "bad", "good").is_err());
        assert_eq!(fs::read(&dest).unwrap(), b"old");
        install(&temp, &dest, "good", "good").unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"new");
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn single_batch_and_resume_do_not_duplicate_the_selected_video() {
    let chosen = Theme::SonGoku.wallpaper().unwrap();
    let all = queue(chosen, true, false, |_| false);
    assert_eq!(all.len(), 9);
    assert_eq!(all[0], chosen);
    assert_eq!(all.iter().map(|w| w.bytes).sum::<u64>(), 42785940);
    assert_eq!(
        queue(chosen, true, false, |w| all[..4].contains(&w)),
        all[4..]
    );
    assert!(queue(chosen, true, false, |_| true).is_empty());
    assert_eq!(queue(chosen, true, true, |_| true), vec![chosen]);
    assert_eq!(queue(chosen, false, false, |_| true), vec![chosen]);
}

#[test]
fn wrong_contents_of_the_right_size_are_rejected() {
    let sample = Wallpaper {
        filename: "sample.mp4",
        bytes: 3,
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    };
    let path = std::env::temp_dir().join(format!("xb-verify-{}", std::process::id()));
    fs::write(&path, b"abc").unwrap();
    assert!(verified(&path, &sample));
    fs::write(&path, b"xyz").unwrap();
    assert!(!verified(&path, &sample));
    fs::remove_file(path).unwrap();
}
