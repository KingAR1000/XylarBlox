use nix::sys::resource::{Resource, setrlimit};
use std::os::unix::process::CommandExt;
use std::process::Command;

pub fn forbid(command: &mut Command) {
    unsafe {
        command.pre_exec(|| Ok(setrlimit(Resource::RLIMIT_CORE, 0, 0)?));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_protected_program_cannot_leave_a_core_dump() {
        let mut command = Command::new("sh");
        command.args(["-c", "ulimit -Hc"]);
        forbid(&mut command);
        let output = command.output().unwrap();
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "0");
    }
}
