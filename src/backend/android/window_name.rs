use crate::backend::paths;
use std::fs;
use std::path::PathBuf;

const LIBRARY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libxylarblox_window_name.so"));

pub fn library() -> anyhow::Result<Option<PathBuf>> {
    if LIBRARY.is_empty() {
        return Ok(None);
    }
    let path = paths::android_directory().join("libxylarblox_window_name.so");
    if fs::read(&path).ok().as_deref() != Some(LIBRARY) {
        let unfinished = path.with_extension("partial");
        fs::write(&unfinished, LIBRARY)?;
        fs::rename(&unfinished, &path)?;
    }
    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_window_title_matches_the_launcher_version() {
        let title = format!("{}\0", crate::APP_TITLE);
        assert!(
            LIBRARY
                .windows(title.len())
                .any(|bytes| bytes == title.as_bytes())
        );
    }
}
