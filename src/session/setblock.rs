use crate::session::{set::Set, time_period::TimePeriod};
use color_eyre::eyre::{self, OptionExt};
use std::iter;
use tokio::time::Duration;
use toml_edit;

#[derive(Clone, Debug, PartialEq)]
pub struct SetBlock {
    set_names: Vec<String>,
    set_duration: Duration,
    repeat: usize,
    intermission: Option<Set>,
}

impl SetBlock {
    pub fn new(
        set_names: Vec<&str>,
        set_duration: Duration,
        repeat: usize,
        intermission: Option<Set>,
    ) -> Self {
        Self {
            set_names: set_names.iter().map(|v| v.to_string()).collect(),
            set_duration,
            repeat,
            intermission,
        }
    }

    pub fn get_set_names(&self) -> Vec<&str> {
        self.set_names.iter().map(|v| v.as_str()).collect()
    }

    pub fn get_mut_set_names(&mut self) -> &mut Vec<String> {
        &mut self.set_names
    }

    pub fn set_set_name(&mut self, idx: usize, set_name: &str) {
        self.set_names[idx] = set_name.to_string();
    }

    pub fn get_set_duration(&self) -> Duration {
        self.set_duration
    }

    pub fn set_set_duration(&mut self, set_duration: Duration) {
        self.set_duration = set_duration;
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

    pub fn iter(&self, skip_intermissions: bool) -> impl Iterator<Item = Set> {
        let mut sets_vec = vec![];
        for set_name in iter::repeat_n(&self.set_names, self.repeat).flatten() {
            sets_vec.push(Set::new(set_name, self.set_duration));
            if !skip_intermissions && let Some(intermission_set) = self.get_intermission() {
                sets_vec.push(intermission_set.clone());
            }
        }

        if !skip_intermissions && let Some(_intermission_set) = self.get_intermission() {
            sets_vec.pop();
        }

        sets_vec.into_iter()
    }

    pub fn get_set_name(&self, idx: usize, skip_intermissions: bool) -> Option<&str> {
        match skip_intermissions {
            true => self.set_names.get(idx).map(|v| v.as_str()),
            false => <&str>::setblock_iter(self, skip_intermissions).nth(idx),
        }
    }

    pub fn get_total_amount_of_sets(&self, count_intermissions: bool) -> usize {
        match (count_intermissions, &self.intermission) {
            (true, Some(_set)) => (self.set_names.len() * self.repeat) * 2 - 1,
            (_, _) => self.set_names.len() * self.repeat,
        }
    }

    pub fn get_timestamps_iterator<'a>(
        &'a self,
        timestamped_intermissions: bool,
    ) -> impl Iterator<Item = Duration> {
        // this method provides an iterator over each set's beginning and end timestamps.
        // if (timestamped_intermissions == false), then the beginning timestamps of the intermissions will be omitted.
        let timestamps_vec = iter::once(Duration::ZERO).chain(
            (Duration::setblock_iter(self, false)).scan(Duration::ZERO, |cumsum, duration| {
                *cumsum += duration;
                Some(*cumsum)
            }),
        );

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
        let set_names = value
            .get("sets")
            .ok_or_eyre("Table must contain an Array named 'sets'.")?
            .as_array()
            .ok_or_eyre("'sets' entry in Table must be an Array.")?
            .iter()
            .map(|set_name| {
                set_name
                    .as_str()
                    .ok_or_eyre("'sets' Array in Table must contain Strings.")
            })
            .collect::<Result<Vec<_>, _>>()?;

        let set_duration = Duration::from_secs(
            value
                .get("set_duration")
                .ok_or_eyre("Table must contain an Integer named 'set_duration'.")?
                .as_integer()
                .ok_or_eyre("'set_duration' entry in Table must be an Integer.")?
                as u64,
        );

        let repeat = value
            .get("repeat")
            .map(|item| item.as_integer().unwrap_or(1))
            .unwrap_or(1) as usize;

        let intermission = match value.get("intermission") {
            Some(toml_edit::Item::Table(inter)) => Some(Set::try_from(inter)?),
            _ => None,
        };

        Ok(Self::new(set_names, set_duration, repeat, intermission))
    }
}

impl From<&SetBlock> for toml_edit::Table {
    fn from(value: &SetBlock) -> Self {
        let mut table = toml_edit::Table::new();

        let sets_array = value
            .get_set_names()
            .iter()
            .map(|set| toml_edit::Value::from(*set))
            .collect::<toml_edit::Array>();
        table.insert("sets", toml_edit::Item::from(sets_array));

        table.insert(
            "set_duration",
            toml_edit::value(value.get_set_duration().as_secs() as i64),
        );

        if value.get_repeat() > 1 {
            table.insert("repeat", toml_edit::value(value.get_repeat() as i64));
        }

        if let Some(intermission_set) = value.get_intermission() {
            table.insert(
                "intermission",
                toml_edit::Item::Table(toml_edit::Table::from(intermission_set)),
            );
        }

        table
    }
}

impl TimePeriod for SetBlock {
    fn get_total_duration(&self) -> Duration {
        let sets_total_duration = self.set_duration * (self.set_names.len() * self.repeat) as u32;
        let intermissions_total_duration = match &self.intermission {
            Some(intermission) => {
                intermission.get_total_duration()
                    * ((self.set_names.len() * self.repeat).saturating_sub(1)) as u32
            }
            None => Duration::ZERO,
        };
        sets_total_duration + intermissions_total_duration
    }
}

pub trait IteratorFromSetBlock<'a> {
    fn setblock_iter(
        set_block: &'a SetBlock,
        skip_intermissions: bool,
    ) -> impl Iterator<Item = Self>;
}

impl<'a> IteratorFromSetBlock<'a> for &'a str {
    fn setblock_iter(
        set_block: &'a SetBlock,
        skip_intermissions: bool,
    ) -> impl Iterator<Item = Self> {
        let mut sets_vec = vec![];
        for set_name in iter::repeat_n(set_block.get_set_names(), set_block.repeat).flatten() {
            sets_vec.push(set_name);
            if !skip_intermissions && let Some(intermission_set) = set_block.get_intermission() {
                sets_vec.push(intermission_set.get_name());
            }
        }

        if !skip_intermissions && let Some(_intermission_set) = set_block.get_intermission() {
            sets_vec.pop();
        }

        sets_vec.into_iter()
    }
}

impl<'a> IteratorFromSetBlock<'a> for Duration {
    fn setblock_iter(set_block: &SetBlock, skip_intermissions: bool) -> impl Iterator<Item = Self> {
        let mut sets_vec = vec![];
        for _set_name in iter::repeat_n(set_block.get_set_names(), set_block.repeat).flatten() {
            sets_vec.push(set_block.set_duration);
            if !skip_intermissions && let Some(intermission_set) = set_block.get_intermission() {
                sets_vec.push(intermission_set.get_total_duration());
            }
        }

        if !skip_intermissions && let Some(_intermission_set) = set_block.get_intermission() {
            sets_vec.pop();
        }

        sets_vec.into_iter()
    }
}
