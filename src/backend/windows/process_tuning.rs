use crate::state::ProcessPriority;

const FIRST_CRASH_CODE: u32 = 0xC000_0000;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ProcessTuning {
    pub priority: ProcessPriority,
    pub saves_power_in_background: bool,
    pub core_limit: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriorityClass {
    BelowNormal,
    Normal,
    AboveNormal,
    High,
}

impl ProcessTuning {
    #[cfg(windows)]
    pub const UNTOUCHED: Self = Self {
        priority: ProcessPriority::Normal,
        saves_power_in_background: false,
        core_limit: 0,
    };

    pub fn rests(self, is_focused: bool) -> bool {
        self.saves_power_in_background && !is_focused
    }

    pub fn priority_class(self, is_focused: bool) -> PriorityClass {
        if self.rests(is_focused) {
            return PriorityClass::BelowNormal;
        }
        match self.priority {
            ProcessPriority::Normal => PriorityClass::Normal,
            ProcessPriority::AboveNormal => PriorityClass::AboveNormal,
            ProcessPriority::High => PriorityClass::High,
        }
    }

    pub fn cores_from(self, available: usize) -> usize {
        if self.core_limit == 0 || self.core_limit >= available.count_ones() {
            return available;
        }
        (0..usize::BITS)
            .map(|core| 1 << core)
            .filter(|core| available & core != 0)
            .take(self.core_limit as usize)
            .fold(0, |cores, core| cores | core)
    }
}

pub fn is_crash(exit_code: u32) -> bool {
    exit_code >= FIRST_CRASH_CODE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roblox_only_rests_while_another_window_is_in_front() {
        let tuning = ProcessTuning {
            priority: ProcessPriority::High,
            saves_power_in_background: true,
            core_limit: 0,
        };
        assert_eq!(tuning.priority_class(true), PriorityClass::High);
        assert_eq!(tuning.priority_class(false), PriorityClass::BelowNormal);

        let untouched = ProcessTuning::default();
        assert_eq!(untouched.priority_class(false), PriorityClass::Normal);
        assert!(!untouched.rests(false));
    }

    #[test]
    fn a_core_limit_keeps_the_first_usable_cores() {
        let limit = |core_limit| ProcessTuning {
            core_limit,
            ..ProcessTuning::default()
        };
        assert_eq!(limit(0).cores_from(0b1111), 0b1111);
        assert_eq!(limit(2).cores_from(0b1111), 0b0011);
        assert_eq!(limit(2).cores_from(0b1010_1000), 0b0010_1000);
        assert_eq!(limit(9).cores_from(0b1111), 0b1111);
    }

    #[test]
    fn closing_roblox_is_not_a_crash() {
        assert!(!is_crash(0));
        assert!(!is_crash(1));
        assert!(is_crash(0xC000_0005));
    }
}
