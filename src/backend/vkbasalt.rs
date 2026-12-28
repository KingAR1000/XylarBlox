use super::implicit_layer;
use crate::state::AppState;
use anyhow::Context;
use gtk::glib;
use std::fs;
use std::path::PathBuf;

const LAYER_MANIFEST: &str = "vkBasalt.json";
const SWITCH_VARIABLE: &str = "ENABLE_VKBASALT";
const CONFIGURATION_VARIABLE: &str = "VKBASALT_CONFIG_FILE";
const CONFIGURATION_FILE: &str = "vkBasalt.conf";
const KEY_ROBLOX_DOES_NOT_USE: &str = "Scroll_Lock";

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
    let configuration = match own_configuration_file() {
        file if file.is_file() => file,
        _ => write_configuration(state.vkbasalt_sharpness(), state.vkbasalt_antialiasing())?,
    };
    Ok(vec![
        (SWITCH_VARIABLE, "1".to_owned()),
        (CONFIGURATION_VARIABLE, configuration.display().to_string()),
    ])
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
    let effects = if antialiasing { "smaa:cas" } else { "cas" };
    let sharpness = f64::from(sharpness) / 100.0;
    format!(
        "effects = {effects}\n\
         casSharpness = {sharpness:.2}\n\
         enableOnLaunch = True\n\
         toggleKey = {KEY_ROBLOX_DOES_NOT_USE}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::configuration;

    #[test]
    fn edges_are_smoothed_before_they_are_sharpened() {
        let both = configuration(40, true);
        assert!(both.contains("effects = smaa:cas\n"));
        assert!(both.contains("casSharpness = 0.40\n"));
        assert!(configuration(0, false).contains("effects = cas\ncasSharpness = 0.00\n"));
    }
}
