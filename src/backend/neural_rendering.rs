use super::{gamescope, gpus, implicit_layer};
use crate::state::{AppState, Client};
use crate::utils::is_running_in_flatpak;

pub const PROJECT_PAGE: &str = "https://github.com/bmitch87/DLSS5VKLayer";
pub const SWITCH_VARIABLE: &str = "VKLayer_DLSS5";
const LAYER_MANIFEST: &str = "VK_LAYER_NV_dlssnr.json";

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
        implicit_layer::is_installed(LAYER_MANIFEST),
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
