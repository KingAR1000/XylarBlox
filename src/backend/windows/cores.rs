#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thread {
    pub number: u32,
    pub core: u32,
    pub speed_class: u32,
}

pub fn fastest(threads: &[Thread], available: usize, wanted: u32) -> usize {
    if wanted == 0 || wanted >= available.count_ones() {
        return available;
    }
    let mut usable: Vec<(bool, u32, Thread)> = Vec::new();
    for number in (0..usize::BITS).filter(|number| available & 1 << number != 0) {
        let thread = threads
            .iter()
            .copied()
            .find(|thread| thread.number == number)
            .unwrap_or(Thread {
                number,
                core: number,
                speed_class: 0,
            });
        let shares_a_core = usable.iter().any(|(_, _, taken)| taken.core == thread.core);
        usable.push((shares_a_core, u32::MAX - thread.speed_class, thread));
    }
    usable.sort_by_key(|(shares_a_core, slowness, thread)| {
        (*shares_a_core, *slowness, thread.number)
    });
    usable
        .iter()
        .take(wanted as usize)
        .fold(0, |cores, (_, _, thread)| cores | 1 << thread.number)
}

#[cfg(windows)]
pub fn threads() -> Vec<Thread> {
    use std::ptr::null_mut;
    use windows_sys::Win32::System::SystemInformation::{
        CpuSetInformation, GetSystemCpuSetInformation, SYSTEM_CPU_SET_INFORMATION,
    };

    const ENTRY_SIZE: usize = size_of::<SYSTEM_CPU_SET_INFORMATION>();
    let mut size = 0;
    unsafe { GetSystemCpuSetInformation(null_mut(), 0, &mut size, null_mut(), 0) };
    let mut entries = vec![SYSTEM_CPU_SET_INFORMATION::default(); size as usize / ENTRY_SIZE];
    let capacity = (entries.len() * ENTRY_SIZE) as u32;
    let known = unsafe {
        GetSystemCpuSetInformation(entries.as_mut_ptr(), capacity, &mut size, null_mut(), 0)
    } != 0;
    if !known {
        return Vec::new();
    }
    entries
        .iter()
        .filter(|entry| entry.Size as usize == ENTRY_SIZE && entry.Type == CpuSetInformation)
        .map(|entry| unsafe { entry.Anonymous.CpuSet })
        .filter(|cpu| cpu.Group == 0)
        .map(|cpu| Thread {
            number: u32::from(cpu.LogicalProcessorIndex),
            core: u32::from(cpu.CoreIndex),
            speed_class: u32::from(cpu.EfficiencyClass),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn processor(cores: &[(u32, u32)]) -> Vec<Thread> {
        let mut threads: Vec<Thread> = Vec::new();
        for (core, &(threads_in_core, speed_class)) in cores.iter().enumerate() {
            for _ in 0..threads_in_core {
                threads.push(Thread {
                    number: threads.len() as u32,
                    core: core as u32,
                    speed_class,
                });
            }
        }
        threads
    }

    #[test]
    fn whole_cores_come_before_their_second_threads() {
        let four_cores = processor(&[(2, 0); 4]);
        assert_eq!(fastest(&four_cores, 0xFF, 4), 0b0101_0101);
        assert_eq!(fastest(&four_cores, 0xFF, 5), 0b0101_0111);
    }

    #[test]
    fn fast_cores_come_before_efficient_ones() {
        let hybrid = processor(&[(1, 0), (1, 0), (2, 1), (2, 1)]);
        assert_eq!(fastest(&hybrid, 0b11_1111, 2), 0b01_0100);
        assert_eq!(fastest(&hybrid, 0b11_1111, 3), 0b01_0101);
    }

    #[test]
    fn no_limit_and_unknown_processors_are_left_alone() {
        assert_eq!(fastest(&[], 0b1111, 0), 0b1111);
        assert_eq!(fastest(&[], 0b1111, 9), 0b1111);
        assert_eq!(fastest(&[], 0b1010_1000, 2), 0b0010_1000);
    }

    #[cfg(windows)]
    #[test]
    fn windows_describes_every_thread() {
        let threads = threads();
        let available = std::thread::available_parallelism().unwrap().get();
        assert!(threads.len() >= available, "{threads:?}");
    }
}
