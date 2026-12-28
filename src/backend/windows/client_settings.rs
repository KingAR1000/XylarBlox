use crate::state::{FastFlagValue, FastFlags};
use anyhow::Context;
use serde_json::{Map, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const CLIENT_SETTINGS_DIRECTORY: &str = "ClientSettings";
const CLIENT_SETTINGS_FILE: &str = "ClientAppSettings.json";
const ORIGINAL_SETTINGS_FILE: &str = "ClientAppSettings.before-xylarblox.json";
const NO_SETTINGS: &str = "{}";

pub fn write(executable: &Path, flags: &FastFlags) -> anyhow::Result<()> {
    let directory = executable
        .parent()
        .context("Roblox has no folder")?
        .join(CLIENT_SETTINGS_DIRECTORY);
    let settings = directory.join(CLIENT_SETTINGS_FILE);
    let original = directory.join(ORIGINAL_SETTINGS_FILE);
    if flags.0.is_empty() {
        restore_original(&settings, &original)
    } else {
        apply(&directory, &settings, &original, flags)
    }
}

fn apply(
    directory: &Path,
    settings: &Path,
    original: &Path,
    flags: &FastFlags,
) -> anyhow::Result<()> {
    let original_contents = match read_if_present(original)? {
        Some(contents) => contents,
        None => {
            let contents = read_if_present(settings)?.unwrap_or_else(|| NO_SETTINGS.to_owned());
            with_flags(&contents, flags)
                .with_context(|| format!("{} isn't valid JSON", settings.display()))?;
            fs::create_dir_all(directory)?;
            fs::write(original, &contents)?;
            contents
        }
    };
    let changed = with_flags(&original_contents, flags)?;
    if read_if_present(settings)?.as_deref() != Some(changed.as_str()) {
        fs::write(settings, changed)?;
    }
    Ok(())
}

fn restore_original(settings: &Path, original: &Path) -> anyhow::Result<()> {
    match read_if_present(original)?.as_deref() {
        None => Ok(()),
        Some(NO_SETTINGS) => {
            fs::write(settings, NO_SETTINGS)?;
            Ok(fs::remove_file(original)?)
        }
        Some(_) => Ok(fs::rename(original, settings)?),
    }
}

fn read_if_present(path: &Path) -> anyhow::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("Couldn't read {}", path.display())),
    }
}

fn with_flags(contents: &str, flags: &FastFlags) -> anyhow::Result<String> {
    let mut settings: Map<String, Value> = serde_json::from_str(contents)?;
    for (name, value) in &flags.0 {
        let value = match value {
            FastFlagValue::Toggle(true) => "True".to_owned(),
            FastFlagValue::Toggle(false) => "False".to_owned(),
            other => other.as_text(),
        };
        settings.insert(name.clone(), Value::String(value));
    }
    Ok(serde_json::to_string_pretty(&settings)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const PLAYER_EXECUTABLE: &str = "RobloxPlayerBeta.exe";

    fn no_flags() -> FastFlags {
        FastFlags::default()
    }

    fn simpler_textures() -> FastFlags {
        no_flags()
            .with(
                "DFFlagTextureQualityOverrideEnabled",
                Some(FastFlagValue::Toggle(true)),
            )
            .with(
                "DFIntTextureQualityOverride",
                Some(FastFlagValue::Number(1)),
            )
    }

    struct Versions(PathBuf);

    impl Versions {
        fn with_player(name: &str) -> (Self, PathBuf) {
            let root =
                std::env::temp_dir().join(format!("xylarblox-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("version-player")).unwrap();
            let player = root.join("version-player").join(PLAYER_EXECUTABLE);
            (Self(root), player)
        }

        fn settings(&self) -> PathBuf {
            self.0
                .join("version-player")
                .join(CLIENT_SETTINGS_DIRECTORY)
                .join(CLIENT_SETTINGS_FILE)
        }

        fn parsed(&self) -> Map<String, Value> {
            serde_json::from_str(&fs::read_to_string(self.settings()).unwrap()).unwrap()
        }
    }

    impl Drop for Versions {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn flags_are_added_once_and_the_original_settings_come_back() {
        let (versions, player) = Versions::with_player("windows-flags");
        let original = r#"{"DFIntTextureQualityOverride": "3", "Mine": "7"}"#;
        fs::create_dir_all(versions.settings().parent().unwrap()).unwrap();
        fs::write(versions.settings(), original).unwrap();

        for _ in 0..2 {
            write(&player, &simpler_textures()).unwrap();
            let settings = versions.parsed();
            assert_eq!(settings["DFIntTextureQualityOverride"], "1");
            assert_eq!(settings["DFFlagTextureQualityOverrideEnabled"], "True");
            assert_eq!(settings["Mine"], "7");
            assert_eq!(settings.len(), simpler_textures().0.len() + 1);
        }

        for _ in 0..2 {
            write(&player, &no_flags()).unwrap();
            assert_eq!(fs::read_to_string(versions.settings()).unwrap(), original);
        }
    }

    #[test]
    fn flags_work_without_earlier_settings() {
        let (versions, player) = Versions::with_player("windows-new-flags");
        write(&player, &no_flags()).unwrap();
        assert!(!versions.settings().exists());

        write(&player, &simpler_textures()).unwrap();
        assert_eq!(versions.parsed().len(), simpler_textures().0.len());
        write(&player, &no_flags()).unwrap();
        assert!(versions.parsed().is_empty());
    }

    #[test]
    fn unreadable_settings_are_left_alone() {
        let (versions, player) = Versions::with_player("windows-broken-settings");
        fs::create_dir_all(versions.settings().parent().unwrap()).unwrap();
        fs::write(versions.settings(), "broken").unwrap();
        assert!(write(&player, &simpler_textures()).is_err());
        write(&player, &no_flags()).unwrap();
        assert_eq!(fs::read_to_string(versions.settings()).unwrap(), "broken");
    }

    #[test]
    fn a_flag_that_was_turned_off_goes_back_to_what_it_was() {
        let (versions, player) = Versions::with_player("windows-changed-flags");
        let flags = |number| no_flags().with("Mine", Some(FastFlagValue::Number(number)));
        write(
            &player,
            &flags(1).with("Other", Some(FastFlagValue::Toggle(true))),
        )
        .unwrap();
        write(&player, &flags(2)).unwrap();
        let settings = versions.parsed();
        assert_eq!(settings["Mine"], "2");
        assert!(!settings.contains_key("Other"));
    }
}
