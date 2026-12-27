#[cfg(windows)]
pub use registry::set_high_performance_gpu;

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

pub fn registry_text(query_output: &str) -> Option<&str> {
    query_output
        .lines()
        .find_map(|line| line.split_once("REG_SZ"))
        .map(|(_, text)| text.trim())
}

#[cfg(windows)]
mod registry {
    use super::{gpu_preferences_to_write, registry_text};
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::{Command, Output};

    const GPU_PREFERENCES_KEY: &str = r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences";
    const WITHOUT_CONSOLE_WINDOW: u32 = 0x0800_0000;

    pub fn set_high_performance_gpu(player: &Path, enabled: bool) -> anyhow::Result<()> {
        let query = reg("query", player, &[])?;
        let output = String::from_utf8_lossy(&query.stdout);
        let current = query
            .status
            .success()
            .then(|| registry_text(&output))
            .flatten();
        let Some(preferences) = gpu_preferences_to_write(current, enabled) else {
            return Ok(());
        };
        let changed = if preferences.is_empty() {
            reg("delete", player, &["/f"])?
        } else {
            reg("add", player, &["/t", "REG_SZ", "/d", &preferences, "/f"])?
        };
        anyhow::ensure!(
            changed.status.success(),
            "Windows refused the graphics preference for {}",
            player.display()
        );
        Ok(())
    }

    fn reg(action: &str, player: &Path, arguments: &[&str]) -> std::io::Result<Output> {
        Command::new("reg.exe")
            .args([action, GPU_PREFERENCES_KEY, "/v"])
            .arg(player)
            .args(arguments)
            .creation_flags(WITHOUT_CONSOLE_WINDOW)
            .output()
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

    #[test]
    fn reads_the_text_reg_prints() {
        let output = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\DirectX\\UserGpuPreferences\r\n    C:\\Roblox\\RobloxPlayerBeta.exe    REG_SZ    GpuPreference=2;\r\n\r\n";
        assert_eq!(registry_text(output), Some("GpuPreference=2;"));
        assert_eq!(registry_text("ERROR"), None);
    }
}
