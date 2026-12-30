use super::{VIDEO_EXTENSIONS, xylarblox_data_directory};
use crate::backend::background::run_task;
use crate::localization::tr;
use crate::state::{AppState, Theme};
use anyhow::ensure;
use gtk::glib;
use gtk::prelude::*;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

fn directory() -> PathBuf {
    xylarblox_data_directory().join("video-presets")
}

pub fn name(file: &str) -> &str {
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}

fn extension(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?;
    VIDEO_EXTENSIONS
        .iter()
        .copied()
        .find(|allowed| allowed.eq_ignore_ascii_case(ext))
}

pub fn available(name_to_save: &str, files: &[String]) -> bool {
    let key = name_to_save.trim().to_lowercase();
    !key.is_empty()
        && !key.starts_with('.')
        && !key.contains(['/', '\\'])
        && !key.chars().any(char::is_control)
        && name_to_save.len() <= 240
        && !Theme::ALL
            .iter()
            .any(|theme| tr(theme.label()).to_lowercase() == key)
        && !files.iter().any(|file| name(file).to_lowercase() == key)
}

fn list(folder: &Path) -> std::io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_file()
            && extension(&entry.path()).is_some()
            && let Ok(file) = entry.file_name().into_string()
            && !file.starts_with('.')
        {
            files.push(file);
        }
    }
    files.sort_by_cached_key(|file| file.to_lowercase());
    Ok(files)
}

pub fn load(state: &AppState) {
    match list(&directory()) {
        Ok(files) => {
            if !state.video_preset().is_empty() && !files.contains(&state.video_preset()) {
                state.set_video_preset("");
            }
            if state.theme() == Theme::OwnVideo
                && state.video_preset().is_empty()
                && state.video_theme_file().is_empty()
            {
                state.set_theme(Theme::default());
            }
            state.set_video_presets(files);
        }
        Err(error) => eprintln!("{error}"),
    }
}

pub fn selected_path(state: &AppState) -> Option<PathBuf> {
    let selected = state.video_preset();
    state
        .video_presets()
        .contains(&selected)
        .then(|| directory().join(selected))
}

pub fn select(state: &AppState, file: &str) {
    let _notifications = state.freeze_notify();
    state.set_video_preset(file);
    state.set_theme(Theme::OwnVideo);
}

fn import(
    folder: &Path,
    source: &Path,
    title: &str,
    update: impl Fn(u64, u64) -> anyhow::Result<()>,
) -> anyhow::Result<String> {
    let title = title.trim();
    ensure!(
        available(title, &list(folder)?),
        "{}",
        tr("Choose a different video name.")
    );
    let invalid = || tr("Choose a video in MP4, WebM or MKV format.");
    let ext = extension(source).ok_or_else(|| anyhow::anyhow!(invalid()))?;
    let file = format!("{title}.{ext}");
    let info = source.metadata()?;
    ensure!(info.is_file() && info.len() > 0, "{}", invalid());
    let mut input = File::open(source)?;
    fs::create_dir_all(folder)?;
    let temp = folder.join(format!(".{}.tmp", glib::uuid_string_random()));
    let mut output = File::create_new(&temp)?;
    let result = (|| {
        let mut copied = 0;
        let mut buffer = vec![0; 256 * 1024];
        loop {
            let count = input.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            output.write_all(&buffer[..count])?;
            copied += count as u64;
            update(copied, info.len())?;
        }
        ensure!(copied == info.len(), "{}", invalid());
        output.sync_all()?;
        fs::hard_link(&temp, folder.join(&file))?;
        Ok(file)
    })();
    let _ = fs::remove_file(temp);
    result
}

pub fn save(state: &AppState, source: PathBuf, title: String) {
    if state.busy() {
        return;
    }
    run_task(
        state,
        move |progress| {
            progress.step(tr("Save video theme"));
            progress.while_cancellable(|| {
                import(&directory(), &source, &title, |done, size| {
                    progress.transferred(done, size);
                    progress.ensure_not_cancelled()
                })
            })
        },
        |state, file| {
            load(state);
            select(state, &file);
        },
    );
}

pub fn remove(state: &AppState, file: &str) {
    if state.busy() || state.video_preset() != file || state.theme() != Theme::OwnVideo {
        return;
    }
    let Some(path) = selected_path(state) else {
        return;
    };
    if let Err(error) = fs::remove_file(path)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        state.report_error(&error.to_string());
        return;
    }
    state.set_theme(Theme::default());
    load(state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_distinct_names_inside_the_preset_folder_are_allowed() {
        let files = vec!["Sunset.mp4".into()];
        for bad in [
            "",
            "  ",
            ".",
            "../oops",
            "bad/name",
            "bad\\name",
            "a\nb",
            "  SUNSET ",
            "monochrome",
        ] {
            assert!(!available(bad, &files), "{bad}");
        }
        assert!(available("Sole & luna 🌙", &files));
        assert_eq!(name("A.B.webm"), "A.B");
    }

    #[test]
    fn saved_video_survives_moving_the_original_and_never_overwrites_a_preset() {
        let root = std::env::temp_dir().join(glib::uuid_string_random().as_str());
        let folder = root.join("themes");
        fs::create_dir(&root).unwrap();
        let original = root.join("test.MP4");
        fs::write(&original, b"first").unwrap();
        let file = import(&folder, &original, "  Oceano  ", |_, _| Ok(())).unwrap();
        fs::rename(&original, root.join("moved.mp4")).unwrap();
        fs::write(&original, b"second").unwrap();
        assert!(import(&folder, &original, "oceano", |_, _| Ok(())).is_err());
        assert_eq!(list(&folder).unwrap(), ["Oceano.mp4"]);
        assert_eq!(fs::read(folder.join(file)).unwrap(), b"first");
        assert_eq!(fs::read(original).unwrap(), b"second");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_or_cancelled_imports_do_not_leave_partial_videos() {
        let root = std::env::temp_dir().join(glib::uuid_string_random().as_str());
        let folder = root.join("themes");
        fs::create_dir(&root).unwrap();
        for file in ["nothing.mkv", "text.txt", "movie.WebM"] {
            let path = root.join(file);
            fs::write(&path, if file == "nothing.mkv" { "" } else { "data" }).unwrap();
            let result = import(&folder, &path, "sample", |_, _| anyhow::bail!("cancelled"));
            assert!(result.is_err());
        }
        assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
        fs::remove_dir_all(root).unwrap();
    }
}
