use color_eyre::eyre::{self, eyre};
use std::{
    num::NonZero,
    ops::{Add, Mul},
    time::Duration,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NonZeroDuration(Duration);

impl NonZeroDuration {
    pub const unsafe fn new_unchecked(duration: Duration) -> Self {
        Self(duration)
    }

    pub const fn new(duration: Duration) -> Option<Self> {
        match duration {
            Duration::ZERO => None,
            _ => Some(Self(duration)),
        }
    }

    pub const fn from_secs(secs: NonZero<u64>) -> Self {
        Self(Duration::from_secs(secs.get()))
    }

    pub const fn from_mins(mins: NonZero<u64>) -> Self {
        Self(Duration::from_mins(mins.get()))
    }
}

impl From<NonZeroDuration> for Duration {
    fn from(non_zero_duration: NonZeroDuration) -> Self {
        non_zero_duration.0
    }
}

impl TryFrom<Duration> for NonZeroDuration {
    type Error = eyre::Report;

    fn try_from(duration: Duration) -> Result<Self, Self::Error> {
        match duration {
            Duration::ZERO => Err(eyre!("NonZeroDuration cannot be zero!")),
            _ => Ok(Self(duration)),
        }
    }
}

impl Add<Self> for NonZeroDuration {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        unsafe { Self::new_unchecked(Duration::from(self) + Duration::from(rhs)) }
    }
}

impl Add<Duration> for NonZeroDuration {
    type Output = Self;

    fn add(self, rhs: Duration) -> Self::Output {
        unsafe { Self::new_unchecked(Duration::from(self) + rhs) }
    }
}

impl Mul<NonZero<u32>> for NonZeroDuration {
    type Output = Self;

    fn mul(self, rhs: NonZero<u32>) -> Self::Output {
        unsafe { Self::new_unchecked(Duration::from(self) * rhs.get()) }
    }
}

pub trait TimePeriod {
    fn get_total_duration(&self) -> NonZeroDuration;
}
