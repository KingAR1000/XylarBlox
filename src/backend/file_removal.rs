use anyhow::bail;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub fn remove_all(paths: Vec<PathBuf>) -> anyhow::Result<u64> {
    let mut freed = 0;
    let mut failures = Vec::new();
    for path in paths {
        if path.symlink_metadata().is_err() {
            continue;
        }
        let size = size_of(&path);
        match remove(&path) {
            Ok(()) => freed += size,
            Err(error) => failures.push(format!("{}: {error}", path.display())),
        }
    }
    if !failures.is_empty() {
        bail!("Emptying the cache failed:\n{}", failures.join("\n"));
    }
    Ok(freed)
}

pub fn is_older_than(path: &Path, age: Duration) -> bool {
    path.symlink_metadata()
        .and_then(|metadata| metadata.modified())
        .is_ok_and(|modified| modified.elapsed().is_ok_and(|elapsed| elapsed > age))
}

pub fn entries_of(directory: &Path) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect()
}

fn remove(path: &Path) -> std::io::Result<()> {
    if path.symlink_metadata()?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

fn size_of(path: &Path) -> u64 {
    let Ok(metadata) = path.symlink_metadata() else {
        return 0;
    };
    if !metadata.is_dir() {
        return metadata.len();
    }
    entries_of(path).iter().map(|entry| size_of(entry)).sum()
}
