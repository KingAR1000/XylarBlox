use nix::sched::{CpuSet, sched_getaffinity, sched_setaffinity};
use nix::unistd::{Pid, getpgid};
use std::fs;

pub struct Cores(CpuSet);

impl Cores {
    pub fn allowed_for(process: i32) -> Option<Self> {
        sched_getaffinity(Pid::from_raw(process)).ok().map(Self)
    }

    pub fn were_reduced_for(&self, process: i32) -> bool {
        Self::allowed_for(process).is_some_and(|now| now.count() < self.count())
    }

    pub fn give_back_to(&self, process_group: i32) {
        for process in processes_in(process_group) {
            for thread in numbers_in(&format!("/proc/{process}/task")) {
                let _ = sched_setaffinity(Pid::from_raw(thread), &self.0);
            }
        }
    }

    fn count(&self) -> usize {
        (0..CpuSet::count())
            .filter(|&core| self.0.is_set(core).unwrap_or(false))
            .count()
    }
}

pub fn processes_in(process_group: i32) -> impl Iterator<Item = i32> {
    numbers_in("/proc").into_iter().filter(move |&process| {
        getpgid(Some(Pid::from_raw(process))) == Ok(Pid::from_raw(process_group))
    })
}

fn numbers_in(directory: &str) -> Vec<i32> {
    fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::Cores;
    use nix::sched::{CpuSet, sched_setaffinity};
    use nix::unistd::Pid;
    use std::os::unix::process::CommandExt;
    use std::process::Command;

    #[test]
    fn a_pinned_process_and_its_children_get_their_cores_back() {
        let mut shell = Command::new("sh")
            .args(["-c", "sleep 30 & wait"])
            .process_group(0)
            .spawn()
            .unwrap();
        let process = shell.id() as i32;
        let before = Cores::allowed_for(process).unwrap();
        assert!(!before.were_reduced_for(process));

        if before.count() > 1 {
            let first = (0..CpuSet::count())
                .find(|&core| before.0.is_set(core).unwrap())
                .unwrap();
            let mut one = CpuSet::new();
            one.set(first).unwrap();
            sched_setaffinity(Pid::from_raw(process), &one).unwrap();
            assert!(before.were_reduced_for(process));
        }

        before.give_back_to(process);
        assert!(!before.were_reduced_for(process));
        let _ = nix::sys::signal::killpg(Pid::from_raw(process), nix::sys::signal::Signal::SIGKILL);
        shell.wait().unwrap();
    }
}
