use super::{gamescope, gpus};
use crate::state::{AppState, Client};
use crate::utils::is_running_in_flatpak;
use gtk::glib;
use std::path::{Path, PathBuf};

pub const PROJECT_PAGE: &str = "https://github.com/bmitch87/DLSS5VKLayer";
pub const SWITCH_VARIABLE: &str = "VKLayer_DLSS5";
const LAYER_MANIFEST: &str = "vulkan/implicit_layer.d/VK_LAYER_NV_dlssnr.json";
const SYSTEM_CONFIGURATION: &str = "/etc";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    NeedsNvidia,
    UnreachableFromFlatpak,
    NeedsLayer,
    NeedsGamescope,
    Ready,
}

pub fn readiness(state: &AppState) -> Readiness {
    readiness_of(
        gpus::has_nvidia(&state.available_gpus()),
        is_running_in_flatpak(),
        layer_is_installed(),
        gamescope::is_used(state, Client::Player),
    )
}

pub fn is_used(state: &AppState) -> bool {
    state.neural_rendering() && readiness(state) == Readiness::Ready
}

fn readiness_of(
    has_nvidia: bool,
    in_flatpak: bool,
    layer_is_installed: bool,
    inside_gamescope: bool,
) -> Readiness {
    if !has_nvidia {
        Readiness::NeedsNvidia
    } else if in_flatpak {
        Readiness::UnreachableFromFlatpak
    } else if !layer_is_installed {
        Readiness::NeedsLayer
    } else if !inside_gamescope {
        Readiness::NeedsGamescope
    } else {
        Readiness::Ready
    }
}

fn layer_is_installed() -> bool {
    layer_is_in(
        [
            glib::user_data_dir(),
            glib::user_config_dir(),
            PathBuf::from(SYSTEM_CONFIGURATION),
        ]
        .into_iter()
        .chain(glib::system_data_dirs()),
    )
}

fn layer_is_in(directories: impl IntoIterator<Item = PathBuf>) -> bool {
    directories
        .into_iter()
        .any(|directory| Path::new(&directory).join(LAYER_MANIFEST).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn says_what_is_missing_starting_from_the_graphics_card() {
        assert_eq!(
            readiness_of(false, false, true, true),
            Readiness::NeedsNvidia
        );
        assert_eq!(
            readiness_of(true, true, true, true),
            Readiness::UnreachableFromFlatpak
        );
        assert_eq!(
            readiness_of(true, false, false, true),
            Readiness::NeedsLayer
        );
        assert_eq!(
            readiness_of(true, false, true, false),
            Readiness::NeedsGamescope
        );
        assert_eq!(readiness_of(true, false, true, true), Readiness::Ready);
    }

    #[test]
    fn finds_the_layer_where_vulkan_looks_for_it() {
        let folder = std::env::temp_dir().join(format!("xylarblox-nr-{}", std::process::id()));
        assert!(!layer_is_in([folder.clone()]));
        let manifest = folder.join(LAYER_MANIFEST);
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "{}").unwrap();
        assert!(layer_is_in([folder.clone()]));
        fs::remove_dir_all(&folder).unwrap();
    }
}
