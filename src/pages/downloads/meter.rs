use std::collections::VecDeque;

const SECONDS_AVERAGED: usize = 6;

#[derive(Default)]
pub struct Meter {
    last_total: Option<u64>,
    recent: VecDeque<u64>,
}

impl Meter {
    pub fn tick(&mut self, total: u64) -> u64 {
        let arrived = self
            .last_total
            .replace(total)
            .map_or(0, |earlier| total.saturating_sub(earlier));
        if self.recent.len() == SECONDS_AVERAGED {
            self.recent.pop_front();
        }
        self.recent.push_back(arrived);
        arrived
    }

    pub fn seconds_left(&self, remaining: u64) -> Option<u64> {
        let arrived: u64 = self.recent.iter().sum();
        (arrived > 0).then(|| (remaining * self.recent.len() as u64).div_ceil(arrived))
    }
}

pub fn readable_speed(bytes_per_second: u64) -> String {
    let bits = bytes_per_second as f64 * 8.0;
    if bits >= 1_000_000.0 {
        format!("{:.1} Mb/s", bits / 1_000_000.0)
    } else {
        format!("{:.0} kb/s", bits / 1_000.0)
    }
}

pub fn readable_time(seconds: u64) -> String {
    match (seconds / 3600, seconds / 60 % 60, seconds % 60) {
        (0, 0, seconds) => format!("{seconds}s"),
        (0, minutes, seconds) => format!("{minutes}min {seconds}s"),
        (hours, minutes, _) => format!("{hours}h {minutes}min"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_left_follows_the_recent_speed() {
        let mut meter = Meter::default();
        assert_eq!(meter.tick(500), 0);
        assert_eq!(meter.seconds_left(1000), None);
        for total in [600, 700, 800, 900, 1000, 1100] {
            assert_eq!(meter.tick(total), 100);
        }
        assert_eq!(meter.seconds_left(1000), Some(10));
    }

    #[test]
    fn speeds_and_times_read_like_a_person_wrote_them() {
        assert_eq!(readable_speed(35_487_500), "283.9 Mb/s");
        assert_eq!(readable_speed(4_125), "33 kb/s");
        assert_eq!(readable_time(3092), "51min 32s");
        assert_eq!(readable_time(9), "9s");
        assert_eq!(readable_time(3700), "1h 1min");
    }
}
