use super::text::null_terminated;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use windows_sys::Win32::Storage::FileSystem::{GetCompressedFileSizeW, INVALID_FILE_SIZE};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

const FAST_TO_READ_ALGORITHM: &str = "/EXE:XPRESS16K";

pub fn set(executable: &Path, compressed: bool) -> anyhow::Result<()> {
    if is_compressed(executable) == compressed {
        return Ok(());
    }
    let Some(directory) = executable.parent() else {
        return Ok(());
    };
    let action = if compressed { "/C" } else { "/U" };
    let finished = Command::new("compact.exe")
        .current_dir(directory)
        .args([action, "/S", "/A", "/I", "/Q", FAST_TO_READ_ALGORITHM, "*"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    anyhow::ensure!(
        finished.status.success(),
        "Windows couldn't change the compression of {}",
        directory.display()
    );
    Ok(())
}

fn is_compressed(file: &Path) -> bool {
    let Ok(metadata) = fs::metadata(file) else {
        return false;
    };
    let path = null_terminated(file);
    let mut high = 0;
    let low = unsafe { GetCompressedFileSizeW(path.as_ptr(), &mut high) };
    let size_on_disk = u64::from(high) << 32 | u64::from(low);
    low != INVALID_FILE_SIZE && size_on_disk < metadata.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresses_and_restores_without_changing_the_files() {
        let version =
            std::env::temp_dir().join(format!("xylarblox compression {}", std::process::id()));
        fs::create_dir_all(version.join("content")).unwrap();
        let executable = version.join("RobloxPlayerBeta.exe");
        let texture = version.join("content").join("texture.dat");
        let contents = b"XylarBlox ".repeat(100_000);
        fs::write(&executable, &contents).unwrap();
        fs::write(&texture, &contents).unwrap();

        for compressed in [true, true, false] {
            set(&executable, compressed).unwrap();
            assert_eq!(is_compressed(&executable), compressed);
            assert_eq!(is_compressed(&texture), compressed);
            assert_eq!(fs::read(&executable).unwrap(), contents);
        }
        fs::remove_dir_all(version).unwrap();
    }
}
