use super::Language;

pub const LANGUAGES: &[Language] = &[
    Language {
        code: "en-US",
        name: "English",
        translations: "",
    },
    Language {
        code: "de-DE",
        name: "Deutsch",
        translations: include_str!("../../data/localization/de-DE.po"),
    },
    Language {
        code: "en-gubby",
        name: "Gubbyglish",
        translations: include_str!("../../data/localization/en-gubby.po"),
    },
    Language {
        code: "en-uwu",
        name: "UwUish",
        translations: include_str!("../../data/localization/en-uwu.po"),
    },
    Language {
        code: "es-AR",
        name: "Español rioplatense",
        translations: include_str!("../../data/localization/es-AR.po"),
    },
    Language {
        code: "es-ES",
        name: "Español",
        translations: include_str!("../../data/localization/es-ES.po"),
    },
    Language {
        code: "it-IT",
        name: "Italiano",
        translations: include_str!("../../data/localization/it-IT.po"),
    },
    Language {
        code: "pl-PL",
        name: "Polski",
        translations: include_str!("../../data/localization/pl-PL.po"),
    },
    Language {
        code: "tr-TR",
        name: "Türkçe",
        translations: include_str!("../../data/localization/tr-TR.po"),
    },
];
