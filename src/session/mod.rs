use color_eyre::eyre::{self, OptionExt};
use std::{fs, iter, num::NonZero, path::Path};
use tokio::time::Duration;
use toml_edit;

use crate::session::{
    set::Set,
    setblock::{IteratorFromSetBlock, SetBlock},
    time_period::{NonZeroDuration, TimePeriod},
};

pub mod default_session_file;
pub mod session_file;
pub mod session_file_handler;
pub mod session_title;
pub mod set;
pub mod setblock;
pub mod time_period;

pub mod default {
    pub mod start_set {
        use super::super::{NonZero, NonZeroDuration};
        pub const NAME: &str = "Warm Up";
        pub const DURATION: NonZeroDuration =
            NonZeroDuration::from_mins(unsafe { NonZero::new_unchecked(3) });
    }

    pub mod setblock {
        use super::super::{NonZero, NonZeroDuration};
        pub const SET_NAME: &str = "Work";
        pub const SET_DURATION: NonZeroDuration =
            NonZeroDuration::from_secs(unsafe { NonZero::new_unchecked(30) });

        pub const INTERMISSION_NAME: &str = "Rest";
        pub const INTERMISSION_DURATION: NonZeroDuration =
            NonZeroDuration::from_secs(unsafe { NonZero::new_unchecked(30) });

        pub const REPEAT: NonZero<usize> = unsafe { NonZero::new_unchecked(20) };
    }

    pub mod end_set {
        use super::super::{NonZero, NonZeroDuration};
        pub const NAME: &str = "Cool Down";
        pub const DURATION: NonZeroDuration =
            NonZeroDuration::from_mins(unsafe { NonZero::new_unchecked(3) });
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    set_block: SetBlock,
    start_set: Option<Set>,
    end_set: Option<Set>,
}

impl Session {
    pub fn new(set_block: SetBlock, start_set: Option<Set>, end_set: Option<Set>) -> Self {
        Self {
            set_block,
            start_set,
            end_set,
        }
    }

    pub fn get_setblock(&self) -> &SetBlock {
        &self.set_block
    }

    pub fn get_mut_setblock(&mut self) -> &mut SetBlock {
        &mut self.set_block
    }

    pub fn get_start_set(&self) -> Option<&Set> {
        self.start_set.as_ref()
    }

    pub fn get_mut_start_set(&mut self) -> Option<&mut Set> {
        self.start_set.as_mut()
    }

    pub fn set_start_set(&mut self, start_set: Set) {
        self.start_set = Some(start_set);
    }

    pub fn remove_start_set(&mut self) {
        self.start_set = None;
    }

    pub fn get_end_set(&self) -> Option<&Set> {
        self.end_set.as_ref()
    }

    pub fn get_mut_end_set(&mut self) -> Option<&mut Set> {
        self.end_set.as_mut()
    }

    pub fn set_end_set(&mut self, end_set: Set) {
        self.end_set = Some(end_set);
    }

    pub fn remove_end_set(&mut self) {
        self.end_set = None;
    }

    pub fn get_intermission(&self) -> Option<&Set> {
        self.get_setblock().get_intermission()
    }

    pub fn get_mut_intermission(&mut self) -> Option<&mut Set> {
        self.get_mut_setblock().get_mut_intermission()
    }

    pub fn set_intermission(&mut self, intermission: Set) {
        self.get_mut_setblock().set_intermission(intermission);
    }

    fn iter<'a, T: From<&'a Set> + IteratorFromSetBlock<'a> + 'a>(
        &'a self,
        skip_intermissions: bool,
    ) -> impl Iterator<Item = T> {
        let mut iters: Vec<Box<dyn Iterator<Item = T>>> = vec![];

        if let Some(start_set) = self.get_start_set() {
            iters.push(Box::new(iter::once(start_set.into())));
        }

        iters.push(Box::new(T::setblock_iter(
            &self.set_block,
            skip_intermissions,
        )));

        if let Some(end_set) = self.get_end_set() {
            iters.push(Box::new(iter::once(end_set.into())));
        }

        iters.into_iter().flatten()
    }

    pub fn get_set<'a, T: From<&'a Set> + IteratorFromSetBlock<'a> + 'a>(
        &'a self,
        idx: usize,
        skip_intermissions: bool,
    ) -> Option<T> {
        self.iter(skip_intermissions).nth(idx)
    }

    pub fn get_total_amount_of_sets(&self, count_intermissions: bool) -> NonZero<usize> {
        let start: usize = match &self.start_set {
            Some(_) => 1,
            None => 0,
        };

        let end: usize = match &self.end_set {
            Some(_) => 1,
            None => 0,
        };

        unsafe {
            NonZero::new_unchecked(
                start
                    + self
                        .set_block
                        .get_total_amount_of_sets(count_intermissions)
                        .get()
                    + end,
            )
        }
    }

    pub fn get_timestamps_iterator(
        &self,
        timestamped_intermissions: bool,
    ) -> impl Iterator<Item = Duration> {
        // this method provides an iterator over each set's beginning and end timestamps.
        // if (timestamped_intermissions == false), then the beginning timestamps of the intermissions will be omitted.
        let mut timestamps_vec = vec![];

        match self.get_start_set() {
            Some(start_set) => {
                timestamps_vec.push(Duration::ZERO);
                timestamps_vec.extend(
                    self.get_setblock()
                        .get_timestamps_iterator(timestamped_intermissions)
                        .map(|timestamp| {
                            timestamp + Duration::from(start_set.get_total_duration())
                        }),
                );
            }
            None => {
                timestamps_vec.extend(
                    self.get_setblock()
                        .get_timestamps_iterator(timestamped_intermissions),
                );
            }
        }

        if let Some(_end_set) = self.get_end_set() {
            timestamps_vec.push(Duration::from(self.get_total_duration()));
        }

        timestamps_vec.into_iter()
    }
}

impl Default for Session {
    fn default() -> Self {
        let set_block = SetBlock::try_new(
            vec![default::setblock::SET_NAME],
            default::setblock::SET_DURATION,
            default::setblock::REPEAT,
            Some(Set::new(
                default::setblock::INTERMISSION_NAME,
                default::setblock::INTERMISSION_DURATION,
            )),
        )
        .expect("Hardcoded default cannot fail.");
        let start_set = Some(Set::new(
            default::start_set::NAME,
            default::start_set::DURATION,
        ));
        let end_set = Some(Set::new(default::end_set::NAME, default::end_set::DURATION));
        Self {
            set_block,
            start_set,
            end_set,
        }
    }
}

impl TryFrom<&toml_edit::Table> for Session {
    type Error = eyre::Report;

    fn try_from(value: &toml_edit::Table) -> Result<Self, Self::Error> {
        let set_block = SetBlock::try_from(value)?;

        let start_set = match value.get("start_set") {
            Some(toml_edit::Item::Table(start_set)) => Some(Set::try_from(start_set)?),
            _ => None,
        };

        let end_set = match value.get("end_set") {
            Some(toml_edit::Item::Table(end_set)) => Some(Set::try_from(end_set)?),
            _ => None,
        };

        Ok(Self::new(set_block, start_set, end_set))
    }
}

impl TryFrom<&Path> for Session {
    type Error = eyre::Report;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        let file_contents = fs::read_to_string(value)?;
        let session_doc = toml_edit::Document::<String>::parse(file_contents)?;
        let session_table = session_doc
            .get("session")
            .ok_or_eyre("toml file does not have a `session` key")?
            .as_table()
            .ok_or_eyre("the `session` key inside the toml file is not a Table")?;
        Self::try_from(session_table)
    }
}

impl From<&Session> for toml_edit::Table {
    fn from(value: &Session) -> Self {
        let mut table = toml_edit::Table::new();

        if let Some(start_set) = value.get_start_set() {
            table.insert(
                "start_set",
                toml_edit::Item::Table(toml_edit::Table::from(start_set)),
            );
        }

        if let Some(end_set) = value.get_end_set() {
            table.insert(
                "end_set",
                toml_edit::Item::Table(toml_edit::Table::from(end_set)),
            );
        }

        let setblock_table = toml_edit::Table::from(value.get_setblock());
        for entry in setblock_table.iter() {
            table.insert(entry.0, entry.1.clone());
        }

        table
    }
}

impl TimePeriod for Session {
    fn get_total_duration(&self) -> NonZeroDuration {
        let start_duration = match &self.start_set {
            Some(set) => Duration::from(set.get_total_duration()),
            None => Duration::ZERO,
        };

        let end_duration = match &self.end_set {
            Some(set) => Duration::from(set.get_total_duration()),
            None => Duration::ZERO,
        };

        self.set_block.get_total_duration() + start_duration + end_duration
    }
}
