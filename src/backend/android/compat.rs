use std::process::Command;

pub const RELEASE_API: &str = "https://api.github.com/repos/luohoa97/cordial/releases/latest";
pub const PROGRAM: &str = "usr/bin/cordial-run";
pub const LAUNCHERS: [&str; 4] = [
    "usr/bin/cordial",
    "usr/bin/cordial-shell",
    "usr/bin/cordial-session",
    "usr/bin/cordial-rosemary",
];

const LEGACY: &str = "CORDIAL_";
const NATIVE: &str = "XYLARBLOX_ANDROID_";
const SETTINGS: [&str; 18] = [
    "PROFILE_ROOT",
    "SHELL_CONFIG",
    "PLUGIN_DIR",
    "SECRET_STORE",
    "BRAND",
    "GAMEMODE",
    "GAMEPAD",
    "PRESENT_MODE",
    "GRAPHICS",
    "AUDIO_LATENCY",
    "TITLE_BAR",
    "THROTTLE",
    "GPU",
    "RENDER_SCALE",
    "FRAME_SPACING",
    "FRAMES_AHEAD",
    "GL_OVERLAY",
    "FULLSCREEN",
];

fn key(name: &str) -> Option<&str> {
    name.strip_prefix(NATIVE)
        .or_else(|| name.strip_prefix(LEGACY))
        .filter(|suffix| SETTINGS.contains(suffix))
}

pub fn inherited(name: &str) -> bool {
    key(name).is_some_and(|suffix| {
        [NATIVE, LEGACY]
            .iter()
            .any(|prefix| std::env::var_os(format!("{prefix}{suffix}")).is_some())
    })
}

pub fn configure(command: &mut Command, native: bool, settings: Vec<(String, String)>) {
    let prefix = if native { NATIVE } else { LEGACY };
    for suffix in SETTINGS {
        let branded = format!("{NATIVE}{suffix}");
        let legacy = format!("{LEGACY}{suffix}");
        if let Some(value) = std::env::var_os(&branded).or_else(|| std::env::var_os(&legacy)) {
            command.env(format!("{prefix}{suffix}"), value);
        }
    }
    for (name, value) in settings {
        if let Some(suffix) = key(&name) {
            let value = if !native && suffix == "BRAND" && value == "xylarblox" {
                "cordial".to_owned()
            } else {
                value
            };
            command.env(format!("{prefix}{suffix}"), value);
        } else {
            command.env(name, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn both_engines_honor_explicit_overrides_and_keep_unrelated_variables() {
        for (native, prefix, brand) in [(true, NATIVE, "xylarblox"), (false, LEGACY, "cordial")] {
            let mut command = Command::new("unused");
            configure(
                &mut command,
                native,
                [
                    ("XYLARBLOX_ANDROID_BRAND", "xylarblox"),
                    ("XYLARBLOX_ANDROID_GRAPHICS", "vulkan"),
                    ("CORDIAL_GRAPHICS", "gles"),
                    ("CORDIAL_FRAME_SPACING", "4"),
                    ("XYLARBLOX_ANDROID_FRAME_SPACING", "0"),
                    ("XYLARBLOX_ANDROID_PROFILE_ROOT", "/isolated"),
                    ("vblank_mode", "0"),
                ]
                .map(|(key, value)| (key.to_owned(), value.to_owned()))
                .to_vec(),
            );
            let get = |name: &str| {
                command
                    .get_envs()
                    .find_map(|(k, v)| (k == OsStr::new(name)).then_some(v).flatten())
                    .unwrap()
                    .to_str()
                    .unwrap()
            };
            assert_eq!(get(&format!("{prefix}BRAND")), brand);
            assert_eq!(get(&format!("{prefix}GRAPHICS")), "gles");
            assert_eq!(get(&format!("{prefix}FRAME_SPACING")), "0");
            assert_eq!(get(&format!("{prefix}PROFILE_ROOT")), "/isolated");
            assert_eq!(get("vblank_mode"), "0");
        }
    }
}
