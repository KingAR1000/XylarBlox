use crate::utils::find_in_path;
use std::path::{Path, PathBuf};

const FLATPAK_EXTENSION_DIRECTORY: &str = "/usr/lib/extensions/vulkan/MangoHud";
const OPENGL_LOADER: &str = "libMangoHud_shim.so";
const OPENGL_OVERLAY: &str = "libMangoHud_opengl.so";
const LIBRARY_DIRECTORIES: [&str; 4] = [
    "/usr/lib/mangohud",
    "/usr/lib64/mangohud",
    "/usr/lib/x86_64-linux-gnu/mangohud",
    "/usr/lib/extensions/vulkan/MangoHud/lib/x86_64-linux-gnu",
];

pub fn is_installed() -> bool {
    find_in_path("mangohud").is_some() || Path::new(FLATPAK_EXTENSION_DIRECTORY).is_dir()
}

pub fn preloaded_for_opengl(already_preloaded: Option<String>) -> Option<String> {
    Some(added_to_preloaded(
        already_preloaded,
        library(OPENGL_LOADER)?,
    ))
}

pub fn opengl_overlay() -> Option<PathBuf> {
    library(OPENGL_OVERLAY)
}

fn library(name: &str) -> Option<PathBuf> {
    LIBRARY_DIRECTORIES
        .iter()
        .map(|directory| Path::new(directory).join(name))
        .find(|library| library.is_file())
}

fn added_to_preloaded(already_preloaded: Option<String>, loader: PathBuf) -> String {
    already_preloaded
        .into_iter()
        .filter(|libraries| !libraries.is_empty())
        .chain([loader.display().to_string()])
        .collect::<Vec<_>>()
        .join(":")
}

#[cfg(test)]
mod tests {
    use super::added_to_preloaded;

    #[test]
    fn libraries_the_user_preloads_are_kept() {
        let with = |preloaded: Option<&str>| {
            added_to_preloaded(preloaded.map(str::to_owned), "/shim.so".into())
        };
        assert_eq!(with(None), "/shim.so");
        assert_eq!(with(Some("")), "/shim.so");
        assert_eq!(with(Some("/other.so")), "/other.so:/shim.so");
    }
}
