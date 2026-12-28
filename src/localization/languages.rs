use super::Language;

pub const LANGUAGES: &[Language] = &[
    Language {
        code: "en-US",
        name: "English",
        translations: "",
    },
    Language {
        code: "it-IT",
        name: "Italiano",
        translations: include_str!("../../data/localization/it-IT.po"),
    },
];
