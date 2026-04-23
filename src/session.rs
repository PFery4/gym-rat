use tokio::time::Duration;

use crate::config::defaults;

pub mod parse;

#[derive(Debug)]
pub struct Set {
    name: String,
    duration: Duration,
}

impl Set {
    pub fn new(name: &str, duration: Duration) -> Self {
        Self {
            name: name.to_string(),
            duration,
        }
    }
}

#[derive(Debug)]
pub struct Session {
    sets: Vec<Set>,
    elapsed_duration: Duration,
}

impl Session {
    pub fn new(mut sets: Vec<Set>, initial_delay: bool) -> Self {
        if initial_delay {
            sets.insert(0, Set::new("Start", defaults::scheduler::INITIAL_DELAY));
        }
        Self {
            sets,
            elapsed_duration: Duration::ZERO,
        }
    }

    pub fn get_total_duration(&self) -> Duration {
        self.sets.iter().map(|set| set.duration).sum()
    }

    pub fn get_total_amount_of_sets(&self) -> usize {
        self.sets.len()
    }

    fn get_cumulative_set_durations_iterator(&self) -> impl Iterator<Item = Duration> {
        self.sets.iter().scan(Duration::ZERO, |cumsum, set| {
            *cumsum += set.duration;
            Some(*cumsum)
        })
    }

    fn get_set_index(&self, d: Duration) -> Option<usize> {
        self.get_cumulative_set_durations_iterator()
            .position(|x| x > d)
    }

    pub fn get_active_set_index(&self) -> Option<usize> {
        self.get_set_index(self.elapsed_duration)
    }

    pub fn get_remaining_duration_until_next_set(&self) -> Option<Duration> {
        Some(
            self.get_cumulative_set_durations_iterator()
                .nth(self.get_active_set_index()?)?
                .saturating_sub(self.elapsed_duration),
        )
    }

    pub fn get_active_set_name(&self) -> Option<&str> {
        Some(&self.sets[self.get_active_set_index()?].name)
    }

    pub fn update(&mut self, duration: Duration) -> bool {
        // returns a bool, which specifies whether the duration update causes the scheduler
        // to have a new active set.

        let is_moving_to_a_new_set = self.get_set_index(duration) != self.get_active_set_index();
        self.elapsed_duration = duration;

        is_moving_to_a_new_set
    }
}
