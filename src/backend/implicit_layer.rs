use gtk::glib;
use std::path::PathBuf;

const MANIFESTS_DIRECTORY: &str = "vulkan/implicit_layer.d";
const SYSTEM_CONFIGURATION: &str = "/etc";
const FLATPAK_EXTENSIONS: &str = "/usr/lib/extensions/vulkan";
const DATA_INSIDE_EXTENSION: &str = "share";

pub fn is_installed(manifest: &str) -> bool {
    is_in(manifest, directories())
}

fn directories() -> impl Iterator<Item = PathBuf> {
    let flatpak_extensions = std::fs::read_dir(FLATPAK_EXTENSIONS)
        .into_iter()
        .flatten()
        .flatten()
        .map(|extension| extension.path().join(DATA_INSIDE_EXTENSION));
    [
        glib::user_data_dir(),
        glib::user_config_dir(),
        PathBuf::from(SYSTEM_CONFIGURATION),
    ]
    .into_iter()
    .chain(glib::system_data_dirs())
    .chain(flatpak_extensions)
}

fn is_in(manifest: &str, directories: impl IntoIterator<Item = PathBuf>) -> bool {
    directories
        .into_iter()
        .any(|directory| directory.join(MANIFESTS_DIRECTORY).join(manifest).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn finds_a_layer_where_vulkan_looks_for_it() {
        let folder = std::env::temp_dir().join(format!("xylarblox-layer-{}", std::process::id()));
        assert!(!is_in("layer.json", [folder.clone()]));
        let manifests = folder.join(MANIFESTS_DIRECTORY);
        fs::create_dir_all(&manifests).unwrap();
        fs::write(manifests.join("layer.json"), "{}").unwrap();
        assert!(is_in("layer.json", [folder.clone()]));
        fs::remove_dir_all(&folder).unwrap();
    }
}
