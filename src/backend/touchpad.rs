use std::fs;
use std::path::Path;

const INPUT_DEVICES: &str = "/sys/class/input";
const MOVES_A_POINTER: u64 = 1;

pub fn is_present() -> bool {
    is_present_in(Path::new(INPUT_DEVICES))
}

fn is_present_in(input_devices: &Path) -> bool {
    fs::read_dir(input_devices)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|device| fs::read_to_string(device.path().join("device/properties")).ok())
        .any(|properties| is_a_touchpad(&properties))
}

fn is_a_touchpad(properties: &str) -> bool {
    properties
        .split_whitespace()
        .last()
        .and_then(|word| u64::from_str_radix(word, 16).ok())
        .is_some_and(|properties| properties & MOVES_A_POINTER != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touchpads_are_told_apart_from_mice_and_touchscreens() {
        assert!(is_a_touchpad("5\n"));
        assert!(is_a_touchpad("1\n"));
        assert!(!is_a_touchpad("0\n"));
        assert!(!is_a_touchpad("2\n"));
        assert!(!is_a_touchpad(""));
    }
}
