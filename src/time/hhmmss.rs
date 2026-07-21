use color_eyre::eyre::{self, eyre};
use std::fmt::Display;
use tokio::time::Duration;

pub struct HhMmSs(u64, u64, u64);

impl TryFrom<Duration> for HhMmSs {
    type Error = eyre::Report;

    fn try_from(value: Duration) -> Result<Self, Self::Error> {
        if value >= Duration::from_hours(100) {
            return Err(eyre!("Can't handle durations longer than 100 hours."));
        }
        let secs = value.as_secs();
        Ok(Self(secs / 3600, (secs / 60) % 60, secs % 60))
    }
}

impl Display for HhMmSs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.0, self.1, self.2)
    }
}
