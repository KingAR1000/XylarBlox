use super::cores;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::Command;

use nix::sched::{CpuSet, sched_getaffinity, sched_setaffinity};
use nix::unistd::Pid;

pub fn limit(command: &mut Command, cores: u32) {
    let Some(cpu_set) = fastest_cores(cores as usize) else {
        return;
    };

    unsafe {
        command.pre_exec(move || {
            if sched_setaffinity(Pid::from_raw(0), &cpu_set).is_ok() {
                Ok(())
            } else {
                Err(io::Error::last_os_error())
            }
        });
    }
}

fn fastest_cores(count: usize) -> Option<CpuSet> {
    if count == 0 {
        return None;
    }

    let allowed = sched_getaffinity(Pid::from_raw(0)).ok()?;
    let numbers = (0..CpuSet::count() as u32)
        .filter(|&number| allowed.is_set(number as usize).unwrap_or(false));
    let chosen = cores::fastest_first(&cores::threads(), numbers);
    if chosen.len() < count {
        return None;
    }

    let mut limited = CpuSet::new();
    for number in chosen.into_iter().take(count) {
        limited.set(number as usize).ok()?;
    }
    Some(limited)
}

#[cfg(test)]
mod tests {
    use super::super::cores;
    use super::{fastest_cores, limit};
    use nix::sched::{CpuSet, sched_getaffinity};
    use nix::unistd::Pid;
    use std::collections::BTreeSet;
    use std::process::Command;

    fn cpus_in(cpu_set: &CpuSet) -> Vec<usize> {
        (0..CpuSet::count())
            .filter(|&cpu| cpu_set.is_set(cpu).unwrap())
            .collect()
    }

    fn allowed_cpus() -> Vec<usize> {
        cpus_in(&sched_getaffinity(Pid::from_raw(0)).unwrap())
    }

    fn nproc_with_limit(cores: u32) -> usize {
        let mut command = Command::new("nproc");
        limit(&mut command, cores);
        let output = command.output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout)
            .unwrap()
            .trim()
            .parse()
            .unwrap()
    }

    #[test]
    fn zero_cores_means_no_limit() {
        assert!(fastest_cores(0).is_none());
    }

    #[test]
    fn separate_cores_are_taken_before_threads_that_share_one() {
        let threads = cores::threads();
        let core_of = |number: usize| {
            threads
                .iter()
                .find(|thread| thread.number as usize == number)
                .map_or(number as u32, |thread| thread.core)
        };
        let whole_cores: BTreeSet<u32> = allowed_cpus().into_iter().map(core_of).collect();
        let limited = cpus_in(&fastest_cores(whole_cores.len()).unwrap());
        assert_eq!(
            limited.into_iter().map(core_of).collect::<BTreeSet<_>>(),
            whole_cores
        );
    }

    #[test]
    fn every_allowed_cpu_can_be_taken() {
        let allowed = allowed_cpus();
        let limited = fastest_cores(allowed.len()).unwrap();
        assert_eq!(cpus_in(&limited), allowed);
    }

    #[test]
    fn more_cores_than_allowed_means_no_limit() {
        assert!(fastest_cores(allowed_cpus().len() + 1).is_none());
    }

    #[test]
    fn limited_command_sees_only_the_limited_cores() {
        assert_eq!(nproc_with_limit(1), 1);
    }

    #[test]
    fn unlimited_command_sees_every_allowed_core() {
        assert_eq!(nproc_with_limit(0), allowed_cpus().len());
    }
}
