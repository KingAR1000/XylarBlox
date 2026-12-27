#[cfg(windows)]
pub use registry_value::set_high_performance_gpu;

const GPU_PREFERENCE_NAME: &str = "GpuPreference=";
const HIGH_PERFORMANCE_GPU: &str = "GpuPreference=2;";

pub fn gpu_preferences_to_write(current: Option<&str>, enabled: bool) -> Option<String> {
    let current = current.unwrap_or_default();
    if enabled {
        (!current.contains(GPU_PREFERENCE_NAME)).then(|| format!("{current}{HIGH_PERFORMANCE_GPU}"))
    } else {
        current
            .contains(HIGH_PERFORMANCE_GPU)
            .then(|| current.replace(HIGH_PERFORMANCE_GPU, ""))
    }
}

#[cfg(windows)]
mod registry_value {
    use super::gpu_preferences_to_write;
    use crate::backend::registry::{self, HKEY_CURRENT_USER};
    use anyhow::Context;
    use std::path::Path;

    const GPU_PREFERENCES_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

    pub fn set_high_performance_gpu(player: &Path, enabled: bool) -> anyhow::Result<()> {
        let name = player
            .to_str()
            .context("Roblox is in a folder Windows can't name")?;
        let current = registry::text(HKEY_CURRENT_USER, GPU_PREFERENCES_KEY, name)
            .map(|text| text.to_string_lossy().into_owned());
        let Some(preferences) = gpu_preferences_to_write(current.as_deref(), enabled) else {
            return Ok(());
        };
        if preferences.is_empty() {
            registry::delete_user_value(GPU_PREFERENCES_KEY, name)
        } else {
            registry::set_user_text(GPU_PREFERENCES_KEY, name, &preferences)
        }
        .with_context(|| format!("Windows refused the graphics preference for {name}"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn writes_the_preference_and_takes_it_back() {
            let player = Path::new(r"C:\XylarBloxTests\RobloxPlayerBeta.exe");
            let saved = || {
                registry::text(
                    HKEY_CURRENT_USER,
                    GPU_PREFERENCES_KEY,
                    player.to_str().unwrap(),
                )
            };
            set_high_performance_gpu(player, true).unwrap();
            assert_eq!(saved().unwrap(), "GpuPreference=2;");
            set_high_performance_gpu(player, false).unwrap();
            assert!(saved().is_none());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_preference_keeps_other_options_and_the_users_choice() {
        let write = gpu_preferences_to_write;
        assert_eq!(write(None, true).as_deref(), Some("GpuPreference=2;"));
        assert_eq!(
            write(Some("VRROptimizeEnable=0;"), true).as_deref(),
            Some("VRROptimizeEnable=0;GpuPreference=2;")
        );
        assert_eq!(write(Some("GpuPreference=1;"), true), None);
        assert_eq!(write(Some("GpuPreference=2;"), true), None);
        assert_eq!(write(Some("GpuPreference=1;"), false), None);
        assert_eq!(write(None, false), None);
        assert_eq!(
            write(Some("VRROptimizeEnable=0;GpuPreference=2;"), false).as_deref(),
            Some("VRROptimizeEnable=0;")
        );
    }
}
