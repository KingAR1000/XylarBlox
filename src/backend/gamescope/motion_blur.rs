use crate::backend::download::hexadecimal;
use crate::localization::tr;
use crate::state::MAX_MOTION_BLUR;
use anyhow::{Context, ensure};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

const SHADER: &str = include_str!("../../../gamescope/motion_blur.fx");
const LICENSE: &str = concat!(
    "Adapted from hypr-motionblur by s1mpl3d\n",
    "https://github.com/s1mpl3d/hypr-motionblur\n\n",
    include_str!("../../../gamescope/LICENSE-hypr-motionblur")
);
const EFFECT: &str = "--reshade-effect";
const COMPOSE: &str = "--force-composition";
const DIRECTORY: &str = ".local/share/gamescope/reshade/Shaders/XylarBlox";

pub(super) fn overridden(options: &[String]) -> bool {
    options.iter().any(|arg| {
        let name = arg.split('=').next().unwrap_or_default();
        matches!(name, EFFECT | "--reshade-technique-idx")
    })
}

pub(super) fn append(
    options: &mut Vec<String>,
    strength: u32,
    program: &Path,
    home: &Path,
) -> anyhow::Result<()> {
    if strength == 0 || overridden(options) {
        return Ok(());
    }
    let help = Command::new(program).arg("--help").output()?;
    ensure!(
        [help.stdout, help.stderr].iter().any(|output| {
            String::from_utf8_lossy(output)
                .split_ascii_whitespace()
                .any(|option| option == EFFECT)
        }),
        "{}",
        tr(
            "Motion blur requires Gamescope with ReShade FX support. Update Gamescope or set motion blur to 0."
        )
    );
    let directory = home.join(DIRECTORY);
    let file = install(&directory, strength)
        .with_context(|| tr("Could not save the Gamescope motion blur shader."))?;
    if !options.iter().any(|option| option == COMPOSE) {
        options.push(COMPOSE.to_owned());
    }
    options.extend([EFFECT.to_owned(), format!("XylarBlox/{file}")]);
    Ok(())
}

fn install(directory: &Path, strength: u32) -> io::Result<String> {
    let strength = strength.min(MAX_MOTION_BLUR);
    let source = format!("#define SHUTTER_PERCENT {strength}\n{SHADER}");
    let digest = hexadecimal(&Sha256::digest(source.as_bytes()));
    let file = format!("MotionBlur-{strength}-{}.fx", &digest[..16]);
    fs::create_dir_all(directory)?;
    save_new(&directory.join("LICENSE-hypr-motionblur"), LICENSE)?;
    save_new(&directory.join(&file), &source)?;
    Ok(file)
}

fn save_new(path: &Path, text: &str) -> io::Result<()> {
    if path.try_exists()? {
        return matching(path, text);
    }
    let temp = path.with_extension(gtk::glib::uuid_string_random().as_str());
    let mut file = fs::File::create_new(&temp)?;
    let result = file
        .write_all(text.as_bytes())
        .and_then(|_| fs::hard_link(&temp, path));
    let _ = fs::remove_file(temp);
    match result {
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => matching(path, text),
        other => other,
    }
}

fn matching(path: &Path, text: &str) -> io::Result<()> {
    if path.symlink_metadata()?.is_file() && fs::read(path)? == text.as_bytes() {
        Ok(())
    } else {
        Err(io::Error::from(io::ErrorKind::AlreadyExists))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn disabled_or_overridden_never_touches_gamescope() {
        for (strength, extra) in [
            (0, "-f"),
            (100, "--reshade-effect custom.fx"),
            (100, "--reshade-effect=custom.fx"),
            (100, "--reshade-technique-idx=2"),
            (100, "--reshade-technique-idx 1"),
        ] {
            let original = shlex::split(extra).unwrap();
            let mut options = original.clone();
            append(&mut options, strength, Path::new(""), Path::new("")).unwrap();
            assert_eq!(options, original);
        }
    }

    #[test]
    fn writes_a_reusable_credited_shader_and_respects_existing_files() {
        let home = std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str());
        fs::create_dir(&home).unwrap();
        let program = home.join("gamescope");
        fs::write(&program, "#!/bin/sh\necho --reshade-effect >&2\n").unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        let mut args = vec![COMPOSE.to_owned()];
        append(&mut args, 75, &program, &home).unwrap();
        let directory = home.join(DIRECTORY);
        let name = install(&directory, 75).unwrap();
        assert_eq!(args, [COMPOSE, EFFECT, &format!("XylarBlox/{name}")]);
        assert!(
            fs::read_to_string(directory.join("LICENSE-hypr-motionblur"))
                .unwrap()
                .contains("s1mpl3d")
        );
        let file = directory.join(name);
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.starts_with("#define SHUTTER_PERCENT 75\n"));
        assert!(text.contains("technique XylarBloxMotionBlur"));
        assert_eq!(
            install(&directory, u32::MAX).unwrap(),
            install(&directory, 200).unwrap()
        );
        fs::write(&file, "edited").unwrap();
        assert!(install(&directory, 75).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "edited");
        fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn unsupported_gamescope_does_not_receive_a_broken_command() {
        let mut args = Vec::new();
        assert!(append(&mut args, 100, Path::new("true"), Path::new("")).is_err());
        assert!(args.is_empty());
    }
}
