use crate::backend::video_themes::{VIDEO_EXTENSIONS, fetch, missing_bytes};
use crate::components::file_row::{Pick, file_row};
use crate::localization::{tr, tr_format};
use crate::state::{AppState, Theme};
use adw::prelude::*;
use gtk::glib;

pub fn video_theme_rows(state: &AppState) -> [gtk::Widget; 3] {
    let own_video = file_row(
        state,
        "video-theme-file",
        tr("Your video"),
        &[Pick::File(VIDEO_EXTENSIONS)],
    );
    state.follow_properties(
        &["theme"],
        glib::clone!(
            #[weak]
            own_video,
            move |state| own_video.set_visible(state.theme() == Theme::OwnVideo)
        ),
    );
    [
        own_video.upcast(),
        missing_wallpaper_row(state).upcast(),
        problem_row(state).upcast(),
    ]
}

fn missing_wallpaper_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder().use_markup(false).build();
    let get_button = gtk::Button::builder()
        .label(tr("Get the video"))
        .css_classes(["suggested-action"])
        .valign(gtk::Align::Center)
        .build();
    let all_button = gtk::Button::builder()
        .label(tr("Download All"))
        .valign(gtk::Align::Center)
        .build();
    for (button, all) in [(&get_button, false), (&all_button, true)] {
        button.connect_clicked(glib::clone!(
            #[weak]
            state,
            move |_| fetch(&state, all)
        ));
        state
            .bind_property("busy", button, "sensitive")
            .invert_boolean()
            .sync_create()
            .build();
        row.add_suffix(button);
    }
    state.follow_properties(
        &["theme", "theme-video", "video-theme-problem", "busy"],
        glib::clone!(
            #[weak]
            row,
            #[weak]
            get_button,
            move |state| {
                let theme = state.theme();
                let Some(wallpaper) = theme.wallpaper() else {
                    row.set_visible(false);
                    return;
                };
                let needs_video =
                    state.theme_video().is_empty() || !state.video_theme_problem().is_empty();
                let bytes = missing_bytes(needs_video.then_some(wallpaper));
                row.set_visible(needs_video || bytes > 0);
                get_button.set_visible(needs_video);

                if needs_video {
                    row.set_title(&tr_format!(
                        "{theme} needs its video once ({size} MB)",
                        theme = theme.label(),
                        size = wallpaper.bytes.div_ceil(1_000_000)
                    ));
                } else {
                    row.set_title(tr("Community videos"));
                }
                row.set_subtitle(&tr_format!(
                    "Download all missing videos ({size} MB)",
                    size = bytes.div_ceil(1_000_000)
                ));
            }
        ),
    );
    row
}

fn problem_row(state: &AppState) -> adw::ActionRow {
    let problem = adw::ActionRow::builder()
        .css_classes(["warning"])
        .use_markup(false)
        .build();
    state
        .bind_property("video-theme-problem", &problem, "title")
        .sync_create()
        .build();
    state
        .bind_property("video-theme-problem", &problem, "visible")
        .transform_to(|_, problem: String| Some(!problem.is_empty()))
        .sync_create()
        .build();
    problem
}
