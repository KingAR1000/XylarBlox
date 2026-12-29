mod languages;

use gtk::glib;
use languages::LANGUAGES;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const SYSTEM_LANGUAGE: &str = translatable("System language");

struct Language {
    code: &'static str,
    name: &'static str,
    translations: &'static str,
}

type Catalog = HashMap<Cow<'static, str>, Cow<'static, str>>;

static CATALOG: OnceLock<Catalog> = OnceLock::new();

pub const fn translatable(text: &'static str) -> &'static str {
    text
}

pub fn tr(text: &str) -> &str {
    CATALOG
        .get()
        .and_then(|catalog| catalog.get(text))
        .map_or(text, |translation| translation)
}

macro_rules! tr_format {
    ($text:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::localization::fill(
            $crate::localization::tr($text),
            &[$((stringify!($name), $value.to_string())),+],
        )
    };
}
pub(crate) use tr_format;

pub fn fill(text: &str, values: &[(&str, String)]) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        filled.push_str(before);
        let value = after.split_once('}').and_then(|(name, remaining)| {
            let (_, value) = values.iter().find(|(known, _)| *known == name)?;
            Some((value, remaining))
        });
        match value {
            Some((value, remaining)) => {
                filled.push_str(value);
                rest = remaining;
            }
            None => {
                filled.push('{');
                rest = after;
            }
        }
    }
    filled.push_str(rest);
    filled
}

pub fn language_names() -> Vec<String> {
    std::iter::once(SYSTEM_LANGUAGE)
        .chain(LANGUAGES.iter().map(|language| language.name))
        .map(str::to_owned)
        .collect()
}

pub fn use_language(chosen_name: &str) {
    let language = LANGUAGES
        .iter()
        .find(|language| language.name == chosen_name)
        .or_else(|| {
            glib::language_names()
                .iter()
                .find_map(|code| language_for(code))
        });
    if let Some(language) = language {
        CATALOG.get_or_init(|| parse_catalog(language.translations));
    }
}

fn language_for(system_code: &str) -> Option<&'static Language> {
    let system_code = system_code.split(['.', '@']).next()?.replace('_', "-");
    let spoken = system_code.split('-').next()?;
    let with_code = |code: &str| LANGUAGES.iter().find(|language| language.code == code);
    with_code(&system_code)
        .or_else(|| with_code(&format!("{spoken}-{}", spoken.to_uppercase())))
        .or_else(|| {
            LANGUAGES
                .iter()
                .find(|language| language.code.split('-').next() == Some(spoken))
        })
}

fn parse_catalog(contents: &str) -> Catalog {
    let mut catalog = Catalog::new();
    for entry in contents.replace("\r\n", "\n").split("\n\n") {
        let is_unfinished = entry
            .lines()
            .any(|line| line.starts_with("#,") && line.contains("fuzzy"));
        let source = field(entry, "msgid ");
        let translation = field(entry, "msgstr ");
        if !is_unfinished && !source.is_empty() && !translation.is_empty() {
            catalog.insert(source.into(), translation.into());
        }
    }
    catalog
}

fn field(entry: &str, keyword: &str) -> String {
    let mut lines = entry.lines().skip_while(|line| !line.starts_with(keyword));
    let first = lines
        .next()
        .and_then(|line| line.strip_prefix(keyword))
        .map(unquote)
        .unwrap_or_default();
    lines
        .take_while(|line| line.starts_with('"'))
        .fold(first, |text, line| text + &unquote(line))
}

fn unquote(quoted: &str) -> String {
    let inside = quoted.trim().trim_start_matches('"');
    let inside = inside.strip_suffix('"').unwrap_or(inside);
    let mut text = String::with_capacity(inside.len());
    let mut characters = inside.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => match characters.next() {
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some(escaped) => text.push(escaped),
                None => {}
            },
            _ => text.push(character),
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(name, _)| name))
            .collect()
    }

    #[test]
    fn values_replace_their_names() {
        let values = [("app", "Roblox".to_owned())];
        assert_eq!(fill("Opening {app}…", &values), "Opening Roblox…");
        assert_eq!(fill("{\"Flag\": 1} {app}", &values), "{\"Flag\": 1} Roblox");
    }

    #[test]
    fn values_are_not_filled_twice() {
        let values = [("a", "{b}".to_owned()), ("b", "wrong".to_owned())];
        assert_eq!(fill("{a}", &values), "{b}");
    }

    #[test]
    fn reads_long_and_escaped_entries() {
        let catalog = parse_catalog(
            "msgid \"\"\nmsgstr \"Language: it\\n\"\n\n#: a.rs:1\nmsgid \"\"\n\"One \"\n\"\\\"two\\\"\"\nmsgstr \"Uno \\\"due\\\"\"\n\n#, fuzzy\nmsgid \"Old\"\nmsgstr \"Vecchio\"\n\nmsgid \"Empty\"\nmsgstr \"\"\n",
        );
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog["One \"two\""], "Uno \"due\"");
    }

    #[test]
    fn system_codes_find_the_closest_language() {
        assert_eq!(language_for("it_IT.UTF-8").unwrap().code, "it-IT");
        assert_eq!(language_for("it_CH").unwrap().code, "it-IT");
        assert_eq!(language_for("en_GB").unwrap().code, "en-US");
        assert_eq!(language_for("es_AR.UTF-8").unwrap().code, "es-AR");
        assert_eq!(language_for("es_MX.UTF-8").unwrap().code, "es-ES");
        assert!(language_for("C").is_none());
    }

    #[test]
    fn translations_keep_every_placeholder() {
        for language in LANGUAGES {
            for (source, translation) in parse_catalog(language.translations) {
                assert_eq!(
                    placeholders(&source),
                    placeholders(&translation),
                    "{}: {source}",
                    language.code
                );
            }
        }
    }

    #[test]
    fn translations_never_break_the_markup_of_a_row() {
        for language in LANGUAGES {
            for (source, translation) in parse_catalog(language.translations) {
                let has_stray_markup = translation.contains('<')
                    || translation.matches('&').count() != translation.matches("&amp;").count();
                assert!(!has_stray_markup, "{}: {source}", language.code);
            }
        }
    }
}
