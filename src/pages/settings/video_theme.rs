use crate::components::custom_ui::open_page;
use crate::components::file_row::{Pick, file_row};
use crate::localization::{tr, tr_format, translatable};
use crate::state::{AppState, Theme};
use adw::prelude::*;
use gtk::glib;

const VIDEO_EXTENSIONS: &[&str] = &["mp4", "webm", "mkv"];
const WHAT_IT_DOES: &str = translatable(
    "Plays a video behind XylarBlox, without sound. It pauses when you use another window and is unloaded while you play.",
);

struct Wallpaper {
    name: &'static str,
    page: &'static str,
    megabytes: u32,
}

macro_rules! wallpapers {
    ($($name:literal, $page:literal, $megabytes:literal;)*) => {
        &[$(Wallpaper {
            name: $name,
            page: concat!("https://moewalls.com/", $page, "-live-wallpaper/"),
            megabytes: $megabytes,
        },)*]
    };
}

const WALLPAPERS: &[Wallpaper] = wallpapers! {
    "Femme Soule", "anime/femme-soule-pink-whiskey-drunken-goddess-reflux", 103;
    "Marin Kitagawa", "anime/marin-kitagawa-smile-my-dress-up-darling", 60;
    "Weathering with You", "anime/amano-hina-looking-at-the-sky-weathering-with-you-z", 63;
    "5 Centimeters per Second", "anime/akari-shinohara-cherry-blossom-road-5-centimeters-per-second", 63;
    "Kyojuro Rengoku", "anime/kyoujurou-rengoku-flame-pillar-kimetsu-no-yaiba", 70;
    "Son Goku", "anime/son-goku-mastered-ultra-instinct-dragon-ball-super", 63;
    "Raphtalia", "anime/raphtalia-sitting-on-swing-looking-at-the-comet-in-the-sky-the-rising-of-the-shield-hero", 46;
    "Goblin Slayer", "anime/goblin-slayer-4", 62;
    "Joker", "anime/joker-persona-5-2", 60;
    "Hatsune Miku", "anime/hatsune-miku-sitting-on-the-top-watching-the-city", 63;
    "Doctor Doom", "movies/doctor-doom-green-aura-avengers-doomsday", 52;
    "The Black Knight", "fantasy/the-black-knight", 28;
    "Mercedes-Benz SL65 AMG", "vehicle/mercedes-benz-sl65-amg-black-series", 32;
};

pub fn video_theme_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Video theme"))
        .description(tr(WHAT_IT_DOES))
        .build();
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

    group.add(&file_row(
        state,
        "video-theme-file",
        tr("Your video"),
        &[Pick::File(VIDEO_EXTENSIONS)],
    ));
    group.add(&problem);
    group.add(&wallpapers_row());
    state.follow_properties(
        &["theme"],
        glib::clone!(
            #[weak]
            group,
            move |state| group.set_visible(state.theme() == Theme::Video)
        ),
    );
    group
}

fn wallpapers_row() -> adw::ExpanderRow {
    let row = adw::ExpanderRow::builder()
        .title(tr("Find a video"))
        .subtitle(tr(
            "Opens MoeWalls in your browser. Download the one you like, then pick it above",
        ))
        .build();
    for wallpaper in WALLPAPERS {
        row.add_row(&wallpaper_row(wallpaper));
    }
    row
}

fn wallpaper_row(wallpaper: &'static Wallpaper) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(wallpaper.name)
        .subtitle(tr_format!(
            "{size} MB on moewalls.com",
            size = wallpaper.megabytes
        ))
        .use_markup(false)
        .activatable(true)
        .build();
    row.add_suffix(&gtk::Image::from_icon_name("adw-external-link-symbolic"));
    row.connect_activated(|row| open_page(row, wallpaper.page));
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wallpaper_says_how_big_it_is_and_appears_once() {
        for (position, wallpaper) in WALLPAPERS.iter().enumerate() {
            assert!(wallpaper.megabytes > 0, "{}", wallpaper.name);
            assert!(
                WALLPAPERS[..position]
                    .iter()
                    .all(|earlier| earlier.page != wallpaper.page)
            );
        }
    }
}
