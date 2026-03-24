use tokio::time::Duration;

#[derive(Debug)]
pub struct Set {
    name: String,
    duration: Duration,
}

impl Set {
    pub fn new(name: String, duration: Duration) -> Self {
        Self { name, duration }
    }
}

#[derive(Debug)]
pub struct Scheduler {
    sets: Vec<Set>
}

impl Scheduler {
    pub fn new(sets: Vec<Set>) -> Self {
        Self { sets }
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

    pub fn get_active_set_index(&self, d: Duration) -> Option<usize> {
        self.get_cumulative_set_durations_iterator().position(|x| x > d)
    }

    pub fn get_remaining_duration_until_next_set(&self, d: Duration) -> Option<Duration> {
        Some(self.get_cumulative_set_durations_iterator().nth(
            self.get_active_set_index(d)?
        )?.saturating_sub(d))
    }

    pub fn get_active_set_name(&self, d: Duration) -> Option<&str> {
        Some(&self.sets[self.get_active_set_index(d)?].name)
    }
}
