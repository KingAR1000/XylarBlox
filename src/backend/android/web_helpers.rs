use crate::utils::{find_in_path, is_executable_file};
use std::env::consts::ARCH;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SANDBOX_PROGRAM: &str = "bwrap";
const SANDBOX_TOOLS: [&str; 2] = [SANDBOX_PROGRAM, "xdg-dbus-proxy"];
const HELPERS_NAME: &str = "webkitgtk-6.0";
const SYSTEM_PROGRAMS: &str = "/usr/bin";
const SYSTEM_LIBRARIES: &str = "/usr/lib";
const DOES_NOTHING: &str = "/usr/bin/true";

pub fn command_words(engine: &Path) -> Vec<OsString> {
    let mounts = mounts(engine);
    let own = |arguments: &[&str]| arguments.iter().map(OsString::from).collect::<Vec<_>>();
    let bundled = [
        own(&["env"]),
        vec![library_path(engine), sandbox_inside(engine).into()],
    ]
    .concat();
    let installed = find_in_path(SANDBOX_PROGRAM).map(|program| vec![program.into()]);
    let words = [Some(bundled), installed]
        .into_iter()
        .flatten()
        .map(|program| [program, mounts.clone()].concat())
        .find(|words| works(words));
    words.unwrap_or_else(|| {
        eprintln!(
            "This system doesn't allow the helpers of the Android runtime's web pages, so signing in through a page may not work."
        );
        Vec::new()
    })
}

pub fn injected_bundle(engine: &Path) -> PathBuf {
    helpers_inside(engine).join("injected-bundle")
}

fn library_path(engine: &Path) -> OsString {
    let mut assignment = OsString::from("LD_LIBRARY_PATH=");
    assignment.push(engine.join("usr/lib"));
    assignment
}

fn sandbox_inside(engine: &Path) -> PathBuf {
    engine.join("usr/bin").join(SANDBOX_PROGRAM)
}

fn helpers_inside(engine: &Path) -> PathBuf {
    engine.join("usr/libexec").join(HELPERS_NAME)
}

fn mounts(engine: &Path) -> Vec<OsString> {
    let expected_libraries = PathBuf::from(format!("{SYSTEM_LIBRARIES}/{ARCH}-linux-gnu"));
    let nearest_existing = if expected_libraries.is_dir() {
        expected_libraries.clone()
    } else {
        PathBuf::from(SYSTEM_LIBRARIES)
    };
    let mut words: Vec<OsString> = ["--dev-bind", "/", "/", "--die-with-parent"]
        .iter()
        .map(OsString::from)
        .collect();
    words.extend(writable_copy_of(&nearest_existing));
    words.extend([
        "--bind".into(),
        helpers_inside(engine).into(),
        expected_libraries.join(HELPERS_NAME).into(),
    ]);

    let missing_tools: Vec<&str> = SANDBOX_TOOLS
        .into_iter()
        .filter(|tool| !is_executable_file(&Path::new(SYSTEM_PROGRAMS).join(tool)))
        .collect();
    if !missing_tools.is_empty() {
        words.extend(writable_copy_of(Path::new(SYSTEM_PROGRAMS)));
    }
    for tool in missing_tools {
        words.extend([
            "--ro-bind".into(),
            engine.join("usr/bin").join(tool).into(),
            Path::new(SYSTEM_PROGRAMS).join(tool).into(),
        ]);
    }
    words.push("--".into());
    words
}

fn writable_copy_of(directory: &Path) -> [OsString; 4] {
    [
        "--overlay-src".into(),
        directory.into(),
        "--tmp-overlay".into(),
        directory.into(),
    ]
}

fn works(words: &[OsString]) -> bool {
    let Some((program, arguments)) = words.split_first() else {
        return false;
    };
    Command::new(program)
        .args(arguments)
        .arg(DOES_NOTHING)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
