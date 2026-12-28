use super::rosemary_features;
use super::runners::Runner;
use crate::state::AppState;
use std::fs;
use std::path::Path;

pub const DEADZONE_VARIABLE: &str = "ROSEMARY_CONTROLLER_DEADZONE";
pub const WIDEST_DEADZONE: u32 = 50;
const INPUT_DEVICES: &str = "/sys/class/input";
const JOYSTICK_PREFIX: &str = "js";
const NAME_FILE: &str = "device/name";

pub fn deadzone_is_supported(state: &AppState) -> bool {
    super::selected_runner(state)
        .filter(Runner::is_installed)
        .is_some_and(|runner| rosemary_features::understands(&runner.executable, DEADZONE_VARIABLE))
}

pub fn connected() -> Vec<String> {
    connected_in(Path::new(INPUT_DEVICES))
}

fn connected_in(devices: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(devices)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|device| {
            device
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(JOYSTICK_PREFIX))
        })
        .filter_map(|device| fs::read_to_string(device.path().join(NAME_FILE)).ok())
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty() && !is_part_of_another(name))
        .collect();
    names.sort();
    names
}

fn is_part_of_another(name: &str) -> bool {
    name.ends_with("Motion Sensors") || name.ends_with("Touchpad") || name.ends_with("(IMU)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_each_controller_once_and_nothing_else() {
        let devices = std::env::temp_dir().join(format!("xylarblox-pads-{}", std::process::id()));
        for (device, name) in [
            ("js0", "Wireless Controller\n"),
            ("js1", "Wireless Controller Motion Sensors\n"),
            ("event3", "AT Translated Set 2 keyboard\n"),
        ] {
            let folder = devices.join(device).join("device");
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("name"), name).unwrap();
        }
        assert_eq!(connected_in(&devices), ["Wireless Controller"]);
        fs::remove_dir_all(&devices).unwrap();
        assert!(connected_in(&devices).is_empty());
    }
}
