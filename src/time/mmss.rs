use std::fmt::Display;

use color_eyre::eyre::{self, eyre};
use tokio::time::Duration;

use crate::session::set::Set;

pub struct MmSs(u64, u64);

impl MmSs {
    pub fn get_mm(&self) -> u64 {
        self.0 / 10
    }
    pub fn get_m(&self) -> u64 {
        self.0 % 10
    }
    pub fn get_ss(&self) -> u64 {
        self.1 / 10
    }
    pub fn get_s(&self) -> u64 {
        self.1 % 10
    }
}

impl From<&Set> for MmSs {
    fn from(value: &Set) -> Self {
        let secs = value.get_duration().as_secs();
        Self(secs / 60, secs % 60)
    }
}

impl TryFrom<Duration> for MmSs {
    type Error = eyre::Report;

    fn try_from(value: Duration) -> Result<Self, Self::Error> {
        if value >= Duration::from_hours(1) {
            return Err(eyre!("Can't handle durations longer than 1 hour."));
        }
        let secs = value.as_secs();
        Ok(Self(secs / 60, secs % 60))
    }
}

impl Display for MmSs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}", self.0, self.1)
    }
}
