use super::{AssetFiles, ModSettings, cursor_presets, custom_font};
use crate::state::CursorStyle;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use zip::ZipArchive;

const OVERLAY_VARIABLE: &str = "XYLARBLOX_ANDROID_OVERLAY";

fn user_overlay() -> PathBuf {
    std::env::var_os(OVERLAY_VARIABLE)
        .map(PathBuf::from)
        .unwrap_or_else(|| gtk::glib::user_config_dir().join("xylarblox/overlay"))
}

pub fn android_overlay_folder() -> io::Result<PathBuf> {
    let path = user_overlay();
    fs::create_dir_all(&path)?;
    Ok(path)
}

pub fn prepare_android(settings: &ModSettings, apk: &Path) -> anyhow::Result<Option<TempDir>> {
    prepare(settings, apk, &user_overlay())
}

fn prepare(settings: &ModSettings, apk: &Path, source: &Path) -> anyhow::Result<Option<TempDir>> {
    if settings.cursor_style == CursorStyle::Stock && !settings.custom_font.is_file() {
        return Ok(None);
    }
    let overlay = tempfile::Builder::new()
        .prefix("xylarblox-assets-")
        .tempdir()?;
    let mut assets = AndroidAssets {
        root: overlay.path().join("content"),
        apk: if settings.custom_font.is_file() {
            Some(ZipArchive::new(File::open(apk)?)?)
        } else {
            None
        },
    };
    cursor_presets::apply(&mut assets, settings)?;
    custom_font::apply(&mut assets, &settings.custom_font)?;
    if source.is_dir() {
        copy_overlay(&source.canonicalize()?, source, overlay.path())?;
    }
    Ok(Some(overlay))
}

fn copy_overlay(root: &Path, source: &Path, destination: &Path) -> io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = destination.join(entry.file_name());
        if kind.is_dir() {
            copy_overlay(root, &entry.path(), &target)?;
        } else {
            let Ok(path) = entry.path().canonicalize() else {
                continue;
            };
            if path.starts_with(root) && path.is_file() {
                crate::utils::create_parent_directory(&target)?;
                fs::copy(path, target)?;
            }
        }
    }
    Ok(())
}

struct AndroidAssets {
    root: PathBuf,
    apk: Option<ZipArchive<File>>,
}

impl AssetFiles for AndroidAssets {
    fn read(&mut self, relative: &Path) -> io::Result<Vec<u8>> {
        let name = format!("assets/content/{}", relative.display());
        let Some(apk) = self.apk.as_mut() else {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        };
        let mut bytes = Vec::new();
        apk.by_name(&name)?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        let prefix = format!("assets/content/{}/", directory.display());
        self.apk
            .iter()
            .flat_map(ZipArchive::file_names)
            .filter_map(Result::ok)
            .filter_map(|name| {
                let name = name.strip_prefix(&prefix)?;
                (!name.is_empty() && !name.contains('/')).then(|| directory.join(name))
            })
            .collect()
    }

    fn place_bytes(&mut self, relative: &Path, bytes: &[u8]) -> io::Result<()> {
        let destination = self.root.join(relative);
        crate::utils::create_parent_directory(&destination)?;
        fs::write(destination, bytes)
    }

    fn place_file(&mut self, relative: &Path, source: &Path) -> io::Result<()> {
        let destination = self.root.join(relative);
        crate::utils::create_parent_directory(&destination)?;
        fs::copy(source, destination)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn presets_use_apk_paths_and_user_files_take_priority() -> anyhow::Result<()> {
        let directory = tempfile::tempdir()?;
        let root = directory.path();
        let apk = root.join("test.apk");
        let mut zip = zip::ZipWriter::new(File::create(&apk)?);
        zip.start_file(
            "assets/content/fonts/families/BuilderSans.json",
            zip::write::SimpleFileOptions::default(),
        )?;
        zip.write_all(br#"{"faces":[{"assetId":"original","weight":400}]}"#)?;
        zip.finish()?;
        let font = root.join("user.ttf");
        fs::write(&font, b"custom font")?;
        let user = root.join("user");
        let cursor = "content/textures/Cursors/KeyboardMouse/ArrowCursor.png";
        crate::utils::create_parent_directory(&user.join(cursor))?;
        fs::write(user.join(cursor), b"user cursor")?;

        let settings = ModSettings {
            custom_font: font,
            custom_cursor: PathBuf::new(),
            cursor_style: CursorStyle::Dot,
            old_character_sounds: false,
            custom_mods: false,
        };
        let overlay = prepare(&settings, &apk, &user)?.expect("preset overlay");
        let path = overlay.path();
        assert_eq!(fs::read(path.join(cursor))?, b"user cursor");
        assert!(
            path.join("content/textures/Cursors/KeyboardMouse/ArrowFarCursor.png")
                .is_file()
        );
        assert_eq!(
            fs::read(path.join("content/fonts/CustomFont.ttf"))?,
            b"custom font"
        );
        let family: serde_json::Value = serde_json::from_slice(&fs::read(
            path.join("content/fonts/families/BuilderSans.json"),
        )?)?;
        assert_eq!(
            family["faces"][0]["assetId"],
            "rbxasset://fonts/CustomFont.ttf"
        );
        assert_eq!(family["faces"][0]["weight"], 400);
        assert!(
            ZipArchive::new(File::open(apk)?)?
                .by_name("assets/content/fonts/CustomFont.ttf")
                .is_err()
        );
        Ok(())
    }
}
