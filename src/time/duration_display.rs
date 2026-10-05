use crate::{screens::timer::seven_segment_display::get_num_string, session::set::Set};
use std::fmt::Display;
use tokio::time::Duration;

const MILLIS_PER_SEC: u128 = 1000;
const MILLIS_PER_MINUTE: u128 = 60 * MILLIS_PER_SEC;
const MILLIS_PER_HOUR: u128 = 60 * MILLIS_PER_MINUTE;

pub struct DurationDisplay {
    hours: u64,
    minutes: u64,
    seconds: u64,
    millis: u64,
}

impl DurationDisplay {
    fn get_display_digits(&self) -> [u64; 9] {
        let hh = (self.hours / 10) % 10;
        let h = self.hours % 10;
        let mm = self.minutes / 10;
        let m = self.minutes % 10;
        let ss = self.seconds / 10;
        let s = self.seconds % 10;
        let ds = self.millis / 100;
        let cs = (self.millis / 10) % 10;
        let ms = self.millis % 10;
        [hh, h, mm, m, ss, s, ds, cs, ms]
    }

    pub fn get_clock_display_digits(&self) -> [&'static str; 9] {
        self.get_display_digits()
            .map(|num| get_num_string(num).expect("input number is a single digit"))
    }
}

impl From<Duration> for DurationDisplay {
    fn from(value: Duration) -> Self {
        let millis = value.as_millis();
        let (hours, millis) = ((millis / MILLIS_PER_HOUR) as u64, millis % MILLIS_PER_HOUR);
        let (minutes, millis) = (
            (millis / MILLIS_PER_MINUTE) as u64,
            millis % MILLIS_PER_MINUTE,
        );
        let (seconds, millis) = (
            (millis / MILLIS_PER_SEC) as u64,
            (millis % MILLIS_PER_SEC) as u64,
        );

        Self {
            hours,
            minutes,
            seconds,
            millis,
        }
    }
}

impl From<&Set> for DurationDisplay {
    fn from(value: &Set) -> Self {
        Self::from(value.get_duration())
    }
}

impl Display for DurationDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.hours != 0 {
            write!(f, "{:02}:", self.hours)?
        }
        write!(f, "{:02}:{:02}", self.minutes, self.seconds)
    }
}
