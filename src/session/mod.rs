use color_eyre::eyre;
use tokio::time::Duration;
use toml;

pub mod parse;
pub mod set;

#[derive(Debug)]
pub struct Session {
    sets: Vec<set::Set>,
    elapsed_duration: Duration,
}

impl TryFrom<&mut toml::Table> for Session {
    type Error = eyre::Report;

    fn try_from(value: &mut toml::Table) -> Result<Self, Self::Error> {
        let sets = set::get_sets(value)?;
        Ok(Session::new(sets))
    }
}

impl Session {
    pub fn new(sets: Vec<set::Set>) -> Self {
        Self {
            sets,
            elapsed_duration: Duration::ZERO,
        }
    }

    pub fn get_sets(&self) -> &Vec<set::Set> {
        &self.sets
    }

    pub fn get_set(&self, idx: usize) -> Option<&set::Set> {
        self.sets.get(idx)
    }

    pub fn get_elapsed_duration(&self) -> &Duration {
        &self.elapsed_duration
    }

    pub fn get_total_duration(&self) -> Duration {
        self.sets.iter().map(|set| set.get_duration()).sum()
    }

    pub fn get_total_amount_of_sets(&self) -> usize {
        self.sets.len()
    }

    fn get_cumulative_set_durations_iterator(&self) -> impl Iterator<Item = Duration> {
        self.sets.iter().scan(Duration::ZERO, |cumsum, set| {
            *cumsum += *set.get_duration();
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
        Some(&self.sets[self.get_active_set_index()?].get_name())
    }

    pub fn update(&mut self, duration: Duration) -> bool {
        // returns a bool, which specifies whether the duration update causes the session
        // to have a new active set.

        let is_moving_to_a_new_set = self.get_set_index(duration) != self.get_active_set_index();
        self.elapsed_duration = duration;

        is_moving_to_a_new_set
    }
}
