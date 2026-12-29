use super::Theme;

#[derive(Debug, PartialEq, Eq)]
pub struct Wallpaper {
    pub page: &'static str,
    pub megabytes: u32,
    pub word_in_file_name: &'static str,
}

macro_rules! wallpapers {
    ($($theme:ident: $page:literal, $megabytes:literal, $word:literal;)*) => {
        impl Theme {
            pub fn wallpaper(self) -> Option<&'static Wallpaper> {
                match self {
                    $(Self::$theme => Some(&Wallpaper {
                        page: concat!("https://moewalls.com/", $page, "-live-wallpaper/"),
                        megabytes: $megabytes,
                        word_in_file_name: $word,
                    }),)*
                    _ => None,
                }
            }
        }
    };
}

wallpapers! {
    FemmeSoule: "anime/femme-soule-pink-whiskey-drunken-goddess-reflux", 103, "femme-soule";
    MarinKitagawa: "anime/marin-kitagawa-smile-my-dress-up-darling", 60, "marin-kitagawa";
    WeatheringWithYou: "anime/amano-hina-looking-at-the-sky-weathering-with-you-z", 63, "amano-hina";
    FiveCentimeters: "anime/akari-shinohara-cherry-blossom-road-5-centimeters-per-second", 63, "akari-shinohara";
    KyojuroRengoku: "anime/kyoujurou-rengoku-flame-pillar-kimetsu-no-yaiba", 70, "rengoku";
    SonGoku: "anime/son-goku-mastered-ultra-instinct-dragon-ball-super", 63, "son-goku";
    Raphtalia: "anime/raphtalia-sitting-on-swing-looking-at-the-comet-in-the-sky-the-rising-of-the-shield-hero", 46, "raphtalia";
    DoctorDoom: "movies/doctor-doom-green-aura-avengers-doomsday", 52, "doctor-doom";
    MercedesSl65: "vehicle/mercedes-benz-sl65-amg-black-series", 32, "sl65";
}
