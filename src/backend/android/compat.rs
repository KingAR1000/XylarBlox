use std::process::Command;

const LEGACY: &str = "CORDIAL_";
const NATIVE: &str = "XYLARBLOX_ANDROID_";
const SETTINGS: [&str; 24] = [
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
    "RESOLUTION",
    "DPI_SCALE",
    "WHEEL_SCALE",
    "NO_DRAG_LOCK",
    "DRAG_LOCK",
    "WORKER_NICE",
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

pub fn configure(command: &mut Command, settings: Vec<(String, String)>) {
    for suffix in SETTINGS {
        let branded = format!("{NATIVE}{suffix}");
        let legacy = format!("{LEGACY}{suffix}");
        if let Some(value) = std::env::var_os(&branded).or_else(|| std::env::var_os(&legacy)) {
            command.env(branded, value);
        }
    }
    for (name, value) in settings {
        if let Some(suffix) = key(&name) {
            command.env(format!("{NATIVE}{suffix}"), value);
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
    fn old_and_new_settings_reach_the_native_runtime() {
        let mut command = Command::new("unused");
        configure(
            &mut command,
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
        assert_eq!(get(&format!("{NATIVE}BRAND")), "xylarblox");
        assert_eq!(get(&format!("{NATIVE}GRAPHICS")), "gles");
        assert_eq!(get(&format!("{NATIVE}FRAME_SPACING")), "0");
        assert_eq!(get(&format!("{NATIVE}PROFILE_ROOT")), "/isolated");
        assert_eq!(get("vblank_mode"), "0");
    }
}
