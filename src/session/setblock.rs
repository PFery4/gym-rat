use crate::session::{set::Set, time_period::TimePeriod};
use color_eyre::eyre::{self, OptionExt};
use std::iter;
use tokio::time::Duration;
use toml_edit;

#[derive(Clone, Debug, PartialEq)]
pub struct SetBlock {
    sets: Vec<Set>,
    repeat: usize,
    intermission: Option<Set>,
}

impl SetBlock {
    pub fn new(sets: Vec<Set>, repeat: usize, intermission: Option<Set>) -> Self {
        Self {
            sets,
            repeat,
            intermission,
        }
    }

    pub fn get_sets(&self) -> &Vec<Set> {
        &self.sets
    }

    pub fn get_mut_sets(&mut self) -> &mut Vec<Set> {
        &mut self.sets
    }

    pub fn get_repeat(&self) -> usize {
        self.repeat
    }

    pub fn set_repeat(&mut self, repeat: usize) {
        self.repeat = repeat;
    }

    pub fn get_intermission(&self) -> Option<&Set> {
        self.intermission.as_ref()
    }

    pub fn get_mut_intermission(&mut self) -> Option<&mut Set> {
        self.intermission.as_mut()
    }

    pub fn set_default_intermission(&mut self) {
        self.intermission = Some(Set::default());
    }

    pub fn remove_intermission(&mut self) {
        self.intermission = None;
    }

    pub fn iter(&self, skip_intermissions: bool) -> impl Iterator<Item = &Set> {
        let mut sets_vec = vec![];
        for set in iter::repeat_n(self.get_sets(), self.repeat).flatten() {
            sets_vec.push(set);
            if !skip_intermissions && let Some(intermission_set) = self.get_intermission() {
                sets_vec.push(intermission_set);
            }
        }

        if !skip_intermissions && let Some(_intermission_set) = self.get_intermission() {
            sets_vec.pop();
        }

        sets_vec.into_iter()
    }

    pub fn get_set(&self, idx: usize, skip_intermissions: bool) -> Option<&Set> {
        match skip_intermissions {
            true => self.sets.get(idx),
            false => self.iter(skip_intermissions).nth(idx),
        }
    }

    pub fn get_total_amount_of_sets(&self, count_intermissions: bool) -> usize {
        match (count_intermissions, &self.intermission) {
            (true, Some(_set)) => (self.sets.len() * self.repeat) * 2 - 1,
            (_, _) => self.sets.len() * self.repeat,
        }
    }

    pub fn get_timestamps_iterator<'a>(
        &'a self,
        timestamped_intermissions: bool,
    ) -> impl Iterator<Item = Duration> {
        // this method provides an iterator over each set's beginning and end timestamps.
        // if (timestamped_intermissions == false), then the beginning timestamps of the intermissions will be omitted.
        let timestamps_vec = iter::once(Duration::ZERO).chain(self.iter(false).scan(
            Duration::ZERO,
            |cumsum, set| {
                *cumsum += set.get_total_duration();
                Some(*cumsum)
            },
        ));

        match timestamped_intermissions {
            true => timestamps_vec.collect::<Vec<Duration>>().into_iter(),
            false => timestamps_vec
                .step_by(2)
                .chain(iter::once(self.get_total_duration()))
                .collect::<Vec<Duration>>()
                .into_iter(),
        }
    }
}

impl TryFrom<&toml_edit::Table> for SetBlock {
    type Error = eyre::Report;

    fn try_from(value: &toml_edit::Table) -> Result<Self, Self::Error> {
        let sets: Result<Vec<_>, _> = value
            .get("sets")
            .ok_or_eyre("Table must contain an Array of Tables named 'sets'.")?
            .as_array_of_tables()
            .ok_or_eyre("'sets' entry in Table must be an Array of Tables.")?
            .iter()
            .map(|table| Set::try_from(table))
            .collect();

        let repeat = value
            .get("repeat")
            .map(|item| item.as_integer().unwrap_or(1))
            .unwrap_or(1) as usize;

        let intermission = match value.get("intermission") {
            Some(toml_edit::Item::Table(inter)) => Some(Set::try_from(inter)?),
            _ => None,
        };

        Ok(Self::new(sets?, repeat, intermission))
    }
}

impl From<&SetBlock> for toml_edit::Table {
    fn from(value: &SetBlock) -> Self {
        let mut table = toml_edit::Table::new();

        if value.get_repeat() > 1 {
            table.insert("repeat", toml_edit::value(value.get_repeat() as i64));
        }

        if let Some(intermission_set) = value.get_intermission() {
            table.insert(
                "intermission",
                toml_edit::Item::Table(toml_edit::Table::from(intermission_set)),
            );
        }

        let sets_array = value
            .get_sets()
            .iter()
            .map(|set| toml_edit::Table::from(set))
            .collect();

        table.insert("sets", toml_edit::Item::ArrayOfTables(sets_array));

        table
    }
}

impl TimePeriod for SetBlock {
    fn get_total_duration(&self) -> Duration {
        let sets_total_duration = (self
            .sets
            .iter()
            .map(|set| set.get_total_duration())
            .sum::<Duration>())
            * (self.repeat as u32);
        let intermissions_total_duration = match &self.intermission {
            Some(intermission) => {
                intermission.get_total_duration()
                    * ((self.sets.len() * self.repeat).saturating_sub(1)) as u32
            }
            None => Duration::ZERO,
        };
        sets_total_duration + intermissions_total_duration
    }
}
