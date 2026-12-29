use super::Theme;

#[derive(Debug, PartialEq, Eq)]
pub struct Wallpaper {
    pub filename: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

impl Wallpaper {
    pub fn url(&self) -> String {
        format!(
            "https://raw.githubusercontent.com/XylarBloxHQ/Community-Themes/main/videos/{}",
            self.filename
        )
    }
}

impl Theme {
    pub fn wallpaper(self) -> Option<&'static Wallpaper> {
        match self {
            Self::FemmeSoule => Some(&Wallpaper {
                filename: "femme-soule-pink-whiskey-drunken-goddess-reflux.mp4",
                bytes: 3521980,
                sha256: "e7c8fc62971ff384d8ad8e93c5aba4bf0732175edb0073b8939ee5830d7a0dbe",
            }),
            Self::MarinKitagawa => Some(&Wallpaper {
                filename: "marin-kitagawa-smile-my-dress-up-darling.mp4",
                bytes: 4608905,
                sha256: "ebbbf1fa4f3b615aaa874df9b815903987f12da730d1b3cbe35daeaad9467c7c",
            }),
            Self::WeatheringWithYou => Some(&Wallpaper {
                filename: "amano-hina-looking-at-the-sky-weathering-with-you.mp4",
                bytes: 4044903,
                sha256: "53a4e40d165fc5f9b585593aeeb5c7b44e64e43d96d024dfce811714fb228ccd",
            }),
            Self::FiveCentimeters => Some(&Wallpaper {
                filename: "akari-shinohara-cherry-blossom-road-5-centimeters-per-second.mp4",
                bytes: 8668210,
                sha256: "9a12ed1412ce803b6bc34f71e0e579c6634a41b126706e23db0387f5817bd7fe",
            }),
            Self::KyojuroRengoku => Some(&Wallpaper {
                filename: "kyoujurou-rengoku-flame-pillar-kimetsu-no-yaiba.mp4",
                bytes: 13009041,
                sha256: "f9a91a96ae1c7e518893cd564c7b1c7fb1602f6c3b4a24dcb03638d4d1a38570",
            }),
            Self::SonGoku => Some(&Wallpaper {
                filename: "son-goku-mastered-ultra-instinct-dragon-ball-super.mp4",
                bytes: 4399983,
                sha256: "763f60610f02b7038c77fa3a924b4a8cdb7262f9e1d77cd75ecf5c55e3a12d76",
            }),
            Self::Raphtalia => Some(&Wallpaper {
                filename: "raphtalia-sitting-on-swing-looking-at-the-comet-in-the-sky-the-rising-of-the-shield-hero.mp4",
                bytes: 2065952,
                sha256: "31d361c4c2ec52ed3f2772f9314c27c9ff4a41e0edf5073b281b9a4a9ea08143",
            }),
            Self::DoctorDoom => Some(&Wallpaper {
                filename: "doctor-doom-green-aura-avengers-doomsday.mp4",
                bytes: 925527,
                sha256: "b4dcd4d8cab8eebcddec4fa9d9c753f0324b129a40f811906ad3215c0d6a3c9a",
            }),
            Self::MercedesSl65 => Some(&Wallpaper {
                filename: "mercedes-benz-sl65-amg-black-series.mp4",
                bytes: 1541439,
                sha256: "21543f24eee5679183d00c27bdc3be606cda498225138639a41e875cb5a09668",
            }),
            _ => None,
        }
    }
}
