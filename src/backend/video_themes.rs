use super::background::run_quietly;
use super::paths::xylarblox_data_directory;
use crate::state::{AppState, Theme};
use crate::theme::Wallpaper;
use crate::utils::create_parent_directory;
use gtk::glib;
use std::cell::Cell;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "webm", "mkv"];
const SITE_IN_FILE_NAME: &str = "moewalls";
const UNFINISHED_DOWNLOAD_EXTENSION: &str = "part";
const UNFINISHED_DOWNLOAD_EXTENSIONS: [&str; 2] = [UNFINISHED_DOWNLOAD_EXTENSION, "crdownload"];
const BYTES_IN_A_MEGABYTE: u64 = 1_000_000;
const TIME_BETWEEN_LOOKS: Duration = Duration::from_secs(1);
const LONGEST_WAIT_IN_LOOKS: u32 = 1800;

thread_local! {
    static WATCHED_FOR: Cell<Option<Theme>> = const { Cell::new(None) };
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FoundVideo {
    path: PathBuf,
    size: u64,
}

pub fn follow(state: &AppState) {
    state.follow_properties(&["theme", "video-theme-file"], |state| {
        show_chosen_video(state);
        keep_an_earlier_download(state);
    });
}

pub fn stop_waiting(state: &AppState) {
    if let Some(theme) = WATCHED_FOR.take() {
        state.set_theme_video_awaited(false);
        clear_transfer_of(state, theme);
    }
}

fn clear_transfer_of(state: &AppState, theme: Theme) {
    if state.transfer_name() == theme.label() {
        state.set_transfer_name("");
    }
}

pub fn downloads_can_be_watched() -> bool {
    downloads_directory().is_some_and(|directory| fs::read_dir(directory).is_ok())
}

pub fn keep(state: &AppState, theme: Theme, video: PathBuf) {
    let kept = kept_video(theme);
    run_quietly(
        move || copy_whole(&video, &kept),
        glib::clone!(
            #[weak]
            state,
            move |copied| match copied {
                Ok(()) => {
                    if state.theme() == theme {
                        state.set_theme_video("");
                        show_chosen_video(&state);
                    }
                }
                Err(error) => state.report_error(&format!("{error:#}")),
            }
        ),
    );
}

pub fn wait_for_download(state: &AppState) {
    let theme = state.theme();
    let (Some(wallpaper), Some(directory)) = (theme.wallpaper(), downloads_directory()) else {
        return;
    };
    if WATCHED_FOR.get() == Some(theme) || !downloads_can_be_watched() {
        return;
    }
    WATCHED_FOR.set(Some(theme));
    state.set_theme_video_awaited(true);
    let already_there: HashSet<PathBuf> = videos_in(&directory)
        .into_iter()
        .map(|video| video.path)
        .collect();
    let unfinished_before: HashSet<PathBuf> = unfinished_downloads_in(&directory)
        .into_iter()
        .map(|download| download.path)
        .collect();
    let mut seen_before = None;
    let mut looks_left = LONGEST_WAIT_IN_LOOKS;
    glib::timeout_add_local(
        TIME_BETWEEN_LOOKS,
        glib::clone!(
            #[weak]
            state,
            #[upgrade_or]
            glib::ControlFlow::Break,
            move || {
                if WATCHED_FOR.get() != Some(theme) {
                    return glib::ControlFlow::Break;
                }
                looks_left -= 1;
                let found = download_of(wallpaper, videos_in(&directory), &already_there);
                let finished = found.is_some() && found == seen_before;
                let still_wanted = state.theme() == theme && state.theme_video().is_empty();
                if still_wanted && !finished && looks_left > 0 {
                    if !state.busy()
                        && let Some(arriving) = unfinished_downloads_in(&directory)
                            .into_iter()
                            .filter(|download| !unfinished_before.contains(&download.path))
                            .max_by_key(|download| download.size)
                    {
                        let expected = u64::from(wallpaper.megabytes) * BYTES_IN_A_MEGABYTE;
                        state.show_transfer(
                            theme.label(),
                            arriving.size,
                            expected.max(arriving.size),
                        );
                    }
                    seen_before = found;
                    return glib::ControlFlow::Continue;
                }
                stop_waiting(&state);
                if still_wanted
                    && finished
                    && let Some(video) = found
                {
                    keep(&state, theme, video.path);
                }
                glib::ControlFlow::Break
            }
        ),
    );
}

fn keep_an_earlier_download(state: &AppState) {
    let theme = state.theme();
    let (Some(wallpaper), Some(directory)) = (theme.wallpaper(), downloads_directory()) else {
        return;
    };
    if !state.theme_video().is_empty() {
        return;
    }
    let videos = videos_in(&directory);
    let already_there = videos.iter().map(|video| video.path.clone()).collect();
    if let Some(video) = download_of(wallpaper, videos, &already_there) {
        keep(state, theme, video.path);
    }
}

fn show_chosen_video(state: &AppState) {
    let theme = state.theme();
    let video = if theme == Theme::OwnVideo {
        state.video_theme_file()
    } else if theme.wallpaper().is_some() && kept_video(theme).is_file() {
        kept_video(theme).display().to_string()
    } else {
        String::new()
    };
    state.set_theme_video(video);
}

fn kept_video(theme: Theme) -> PathBuf {
    let name = theme.label().to_lowercase().replace(' ', "-");
    xylarblox_data_directory()
        .join("video-themes")
        .join(format!("{name}.video"))
}

fn copy_whole(video: &Path, kept: &Path) -> anyhow::Result<()> {
    let unfinished = kept.with_extension(UNFINISHED_DOWNLOAD_EXTENSION);
    create_parent_directory(kept)?;
    fs::copy(video, &unfinished)?;
    fs::rename(&unfinished, kept)?;
    Ok(())
}

fn downloads_directory() -> Option<PathBuf> {
    glib::user_special_dir(glib::UserDirectory::Downloads)
}

fn videos_in(directory: &Path) -> Vec<FoundVideo> {
    files_ending_with(VIDEO_EXTENSIONS, directory)
        .into_iter()
        .filter(|video| video.size > 0 && !is_still_downloading(&video.path))
        .collect()
}

fn unfinished_downloads_in(directory: &Path) -> Vec<FoundVideo> {
    files_ending_with(&UNFINISHED_DOWNLOAD_EXTENSIONS, directory)
}

fn files_ending_with(extensions: &[&str], directory: &Path) -> Vec<FoundVideo> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let size = entry.metadata().ok().filter(fs::Metadata::is_file)?.len();
            let has_the_ending = path.extension().is_some_and(|extension| {
                extensions
                    .iter()
                    .any(|known| extension.eq_ignore_ascii_case(known))
            });
            has_the_ending.then_some(FoundVideo { path, size })
        })
        .collect()
}

fn is_still_downloading(video: &Path) -> bool {
    let mut unfinished = video.as_os_str().to_owned();
    unfinished.push(".");
    unfinished.push(UNFINISHED_DOWNLOAD_EXTENSION);
    Path::new(&unfinished).exists()
}

fn download_of(
    wallpaper: &Wallpaper,
    videos: Vec<FoundVideo>,
    already_there: &HashSet<PathBuf>,
) -> Option<FoundVideo> {
    videos
        .into_iter()
        .filter_map(|video| {
            let name = comparable_name(&video.path);
            let is_new = !already_there.contains(&video.path);
            let names_the_wallpaper = name.contains(wallpaper.word_in_file_name);
            let names_the_site = name.contains(SITE_IN_FILE_NAME);
            let certainty = [is_new, names_the_wallpaper, names_the_site]
                .into_iter()
                .filter(|sign| *sign)
                .count();
            (certainty >= 2).then_some(((names_the_wallpaper, certainty), video))
        })
        .max_by_key(|(certainty, _)| *certainty)
        .map(|(_, video)| video)
}

fn comparable_name(video: &Path) -> String {
    video
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
        .replace([' ', '_', '.'], "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TemporaryFolder(PathBuf);

    impl TemporaryFolder {
        fn new(name: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("xylarblox-{name}-{}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }
    }

    impl Drop for TemporaryFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn found(name: &str) -> FoundVideo {
        FoundVideo {
            path: PathBuf::from(name),
            size: 1,
        }
    }

    fn chosen(videos: &[&str], already_there: &[&str]) -> Option<PathBuf> {
        download_of(
            Theme::SonGoku.wallpaper().unwrap(),
            videos.iter().map(|name| found(name)).collect(),
            &already_there.iter().map(PathBuf::from).collect(),
        )
        .map(|video| video.path)
    }

    #[test]
    fn the_downloaded_wallpaper_is_told_apart_from_other_videos() {
        let wallpaper = "Son Goku Ultra Instinct - MoeWalls.mp4";
        assert_eq!(
            chosen(&["holiday.mp4", wallpaper], &["holiday.mp4"]),
            Some(PathBuf::from(wallpaper))
        );
        assert_eq!(chosen(&[wallpaper], &[wallpaper]), Some(wallpaper.into()));
        assert_eq!(chosen(&["holiday.mp4"], &[]), None);
        assert_eq!(
            chosen(&["my_son_goku_edit.mp4"], &["my_son_goku_edit.mp4"]),
            None
        );
        assert_eq!(
            chosen(&["raphtalia-moewalls-com.mp4", "son-goku.mp4"], &[]),
            Some("son-goku.mp4".into())
        );
    }

    #[test]
    fn a_download_counts_only_once_it_is_complete() {
        let directory = TemporaryFolder::new("downloads");
        let video = directory.0.join("wallpaper.MP4");
        fs::write(&video, "").unwrap();
        fs::write(directory.0.join("notes.txt"), "text").unwrap();
        assert!(videos_in(&directory.0).is_empty());
        fs::write(&video, "frames").unwrap();
        let unfinished = directory.0.join("wallpaper.MP4.part");
        fs::write(&unfinished, "frames").unwrap();
        assert!(videos_in(&directory.0).is_empty());
        assert_eq!(unfinished_downloads_in(&directory.0).len(), 1);
        fs::remove_file(unfinished).unwrap();
        assert_eq!(videos_in(&directory.0).len(), 1);
    }

    #[test]
    fn a_kept_video_replaces_the_earlier_one_whole() {
        let directory = TemporaryFolder::new("kept-video");
        let video = directory.0.join("download.mp4");
        let kept = directory.0.join("video-themes/son-goku.video");
        for content in ["first", "second"] {
            fs::write(&video, content).unwrap();
            copy_whole(&video, &kept).unwrap();
            assert_eq!(fs::read_to_string(&kept).unwrap(), content);
        }
        assert_eq!(fs::read_dir(kept.parent().unwrap()).unwrap().count(), 1);
        assert!(video.exists());
    }
}
