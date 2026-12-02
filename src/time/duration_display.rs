use crate::{
    screens::timer::seven_segment_display::{self, SingleDigitBase10},
    session::set::Set,
};
use std::fmt::Display;
use tokio::time::Duration;

pub struct DurationDisplay {
    hours: Vec<SingleDigitBase10>,
    minutes: [SingleDigitBase10; 2],
    seconds: [SingleDigitBase10; 2],
    millis: [SingleDigitBase10; 3],
}

impl DurationDisplay {
    pub fn get_hours(&self) -> &Vec<SingleDigitBase10> {
        &self.hours
    }

    pub fn get_minutes(&self) -> &[SingleDigitBase10; 2] {
        &self.minutes
    }

    pub fn get_seconds(&self) -> &[SingleDigitBase10; 2] {
        &self.seconds
    }

    pub fn get_millis(&self) -> &[SingleDigitBase10; 3] {
        &self.millis
    }
}

impl From<Duration> for DurationDisplay {
    fn from(value: Duration) -> Self {
        let millis = value.subsec_millis() as u64;
        let seconds = value.as_secs();
        let (minutes, seconds) = (seconds / 60, seconds % 60);
        let (hours, minutes) = (minutes / 60, minutes % 60);

        let millis = seven_segment_display::split_digits_into_array::<3>(millis);
        let seconds = seven_segment_display::split_digits_into_array::<2>(seconds);
        let minutes = seven_segment_display::split_digits_into_array::<2>(minutes);
        let hours = seven_segment_display::split_digits_into_vec(hours);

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
        Self::from(Duration::from(value.get_duration()))
    }
}

impl Display for DurationDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.hours.len() != 0 {
            for digit in self.hours.iter().rev() {
                write!(f, "{}", digit)?;
            }
            write!(f, ":")?;
        }
        write!(
            f,
            "{}{}:{}{}",
            self.minutes[1], self.minutes[0], self.seconds[1], self.seconds[0]
        )
    }
}
