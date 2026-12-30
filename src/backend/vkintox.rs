use super::implicit_layer;
use crate::state::AppState;
use anyhow::Context;
use gtk::glib;
use std::fs;
use std::path::PathBuf;

const LAYER_MANIFEST: &str = "VKIntox.json";
pub const SWITCH_VARIABLE: &str = "ENABLE_VKINTOX";
pub const CONFIGURATION_VARIABLE: &str = "VKINTOX_CONFIG_FILE";
const CONFIGURATION_FILE: &str = "VKIntox.conf";

pub fn is_installed() -> bool {
    implicit_layer::is_installed(LAYER_MANIFEST)
}

pub fn own_configuration_file() -> PathBuf {
    glib::user_config_dir()
        .join("xylarblox")
        .join(CONFIGURATION_FILE)
}

pub fn environment(state: &AppState) -> anyhow::Result<Vec<(&'static str, String)>> {
    if !state.vkbasalt() || !is_installed() {
        return Ok(Vec::new());
    }
    let configured = |key| {
        state
            .environment_variables()
            .enabled()
            .any(|variable| variable.name == key)
            || std::env::var_os(key).is_some()
    };
    let mut environment = Vec::new();
    if !configured(SWITCH_VARIABLE) {
        environment.push((SWITCH_VARIABLE, "1".to_owned()));
    }
    if configured(CONFIGURATION_VARIABLE) {
        return Ok(environment);
    }
    let configuration = match own_configuration_file() {
        file if file.is_file() => file,
        _ => write_configuration(state.vkbasalt_sharpness(), state.vkbasalt_antialiasing())?,
    };
    environment.push((CONFIGURATION_VARIABLE, configuration.display().to_string()));
    Ok(environment)
}

fn write_configuration(sharpness: u32, antialiasing: bool) -> anyhow::Result<PathBuf> {
    let directory = glib::user_cache_dir().join("xylarblox");
    let file = directory.join(CONFIGURATION_FILE);
    fs::create_dir_all(&directory)
        .and_then(|()| fs::write(&file, configuration(sharpness, antialiasing)))
        .with_context(|| format!("Couldn't save {}", file.display()))?;
    Ok(file)
}

fn configuration(sharpness: u32, antialiasing: bool) -> String {
    let effects = if antialiasing { "SMAA:CAS" } else { "CAS" };
    let sharpness = f64::from(sharpness.min(100)) / 100.0;
    format!("effects = {effects}\nCAS.Sharpening = {sharpness:.2}\n")
}

#[cfg(test)]
mod tests {
    use super::configuration;

    #[test]
    fn edges_are_smoothed_before_they_are_sharpened() {
        let both = configuration(40, true);
        assert!(both.contains("effects = SMAA:CAS\n"));
        assert!(both.contains("CAS.Sharpening = 0.40\n"));
        assert!(configuration(0, false).contains("effects = CAS\nCAS.Sharpening = 0.00\n"));
    }
}
