use crate::{screens::timer::seven_segment_display::get_num_string, session::set::Set};
use std::fmt::Display;
use tokio::time::Duration;

pub struct DurationDisplay(
    u64, // hours
    u64, // minutes
    u64, // seconds
);

impl DurationDisplay {
    fn get_clock_digits(&self) -> [u64; 6] {
        let hh = (self.0 / 10) % 10;
        let h = self.0 % 10;
        let mm = self.1 / 10;
        let m = self.1 % 10;
        let ss = self.2 / 10;
        let s = self.2 % 10;
        [hh, h, mm, m, ss, s]
    }

    pub fn get_clock_display_digits(&self) -> [&'static str; 6] {
        let get_display_digit = |num| get_num_string(num).expect("input number is a single digit");
        self.get_clock_digits().map(|num| get_display_digit(num))
    }
}

impl From<Duration> for DurationDisplay {
    fn from(value: Duration) -> Self {
        let secs = value.as_secs();
        Self(secs / 3600, (secs / 60) % 60, secs % 60)
    }
}

impl From<&Set> for DurationDisplay {
    fn from(value: &Set) -> Self {
        Self::from(value.get_duration())
    }
}

impl Display for DurationDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 != 0 {
            write!(f, "{:02}:", self.0)?
        }
        write!(f, "{:02}:{:02}", self.1, self.2)
    }
}
