use color_eyre::eyre;
use std::{fs, path::Path};
use tokio::time::Duration;
// use toml::{self, Value::Table};
use toml_edit;

use crate::{
    config,
    session::{set::Set, setblock::SetBlock, time_period::TimePeriod},
};

pub mod session_file;
pub mod set;
pub mod setblock;
pub mod time_period;

#[derive(Debug)]
pub struct Session {
    set_block: SetBlock,
    start_set: Option<Set>,
    end_set: Option<Set>,
    elapsed_duration: Duration,
}

impl Session {
    pub fn new(set_block: SetBlock, start_set: Option<Set>, end_set: Option<Set>) -> Self {
        Self {
            set_block,
            start_set,
            end_set,
            elapsed_duration: Duration::ZERO,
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

    pub fn set_default_start_set(&mut self) {
        self.start_set = Some(Set::default());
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

    pub fn set_default_end_set(&mut self) {
        self.end_set = Some(Set::default());
    }

    pub fn remove_end_set(&mut self) {
        self.end_set = None;
    }

    fn iter(&self) -> SessionIter<'_> {
        SessionIter {
            session: self,
            idx: 0,
        }
    }

    pub fn get_set(&self, idx: usize) -> Option<&Set> {
        if idx >= self.get_total_amount_of_sets() {
            return None;
        }

        if idx == 0
            && let Some(start_set) = &self.start_set
        {
            return Some(start_set);
        }

        if idx == self.get_total_amount_of_sets() - 1
            && let Some(end_set) = &self.end_set
        {
            return Some(end_set);
        }

        let set_block_idx = match &self.start_set {
            Some(_) => idx - 1,
            None => idx,
        };

        self.set_block.get_set(set_block_idx)
    }

    pub fn get_total_amount_of_sets(&self) -> usize {
        let start: usize = match &self.start_set {
            Some(_) => 1,
            None => 0,
        };

        let end: usize = match &self.end_set {
            Some(_) => 1,
            None => 0,
        };

        start + self.set_block.get_total_amount_of_sets() + end
    }

    fn get_cumulative_set_durations_iterator(&self) -> impl Iterator<Item = Duration> {
        self.iter().scan(Duration::ZERO, |cumsum, set| {
            *cumsum += set.get_total_duration();
            Some(*cumsum)
        })
    }

    fn get_set_index(&self, d: Duration) -> Option<usize> {
        self.get_cumulative_set_durations_iterator()
            .position(|x| x > d)
    }

    pub fn get_current_set_index(&self) -> Option<usize> {
        self.get_set_index(self.elapsed_duration)
    }

    pub fn get_remaining_duration_until_next_set(&self) -> Option<Duration> {
        Some(
            self.get_cumulative_set_durations_iterator()
                .nth(self.get_current_set_index()?)?
                .saturating_sub(self.elapsed_duration),
        )
    }

    pub fn get_current_set_name(&self) -> Option<&str> {
        match self.get_current_set_index() {
            Some(idx) => Some(self.get_set(idx)?.get_name()),
            None => None,
        }
    }

    pub fn update(&mut self, duration: Duration) -> bool {
        // returns a bool, which specifies whether the duration update causes the session
        // to have a new active set.

        let is_moving_to_a_new_set = self.get_set_index(duration) != self.get_current_set_index();
        self.elapsed_duration = duration;

        is_moving_to_a_new_set
    }
}

impl Default for Session {
    fn default() -> Self {
        let default_session_path = config::get_config_dir()
            .map(|path| path.join(config::defaults::session::DEFAULT_SESSION_FILE_NAME));

        if let Ok(path) = default_session_path
            && path.exists()
            && let Ok(session) = Self::try_from(path.as_path())
        {
            session
        } else {
            // Self::try_from(
            //     &config::defaults::session::DEFAULT_SESSION_TOML_FILE
            //         .parse::<toml::Table>()
            //         .expect("Hardcoded default Session file cannot fail parsing into a toml::Table instance"),
            // )
            // .expect("Hardcoded default Session file cannot fail conversion into a Session instance")
            Self::try_from(
                toml_edit::Document::<&str>::parse(
                    config::defaults::session::DEFAULT_SESSION_TOML_FILE
                )
                .expect("Hardcoded default Session file cannot fail to parse into a toml_edit::Document instance")
                .as_table()
            )
            .expect("Hardcoded default Session file cannot fail to convert into a Session instance")
        }
    }
}

// impl TryFrom<&toml::Table> for Session {
//     type Error = eyre::Report;

//     fn try_from(value: &toml::Table) -> Result<Self, Self::Error> {
//         let sets_block = SetBlock::try_from(value)?;

//         let start_set = match value.get("start_set") {
//             Some(Table(start)) => Some(Set::try_from(start)?),
//             _ => None,
//         };

//         let end_set = match value.get("end_set") {
//             Some(Table(end)) => Some(Set::try_from(end)?),
//             _ => None,
//         };

//         Ok(Self::new(sets_block, start_set, end_set))
//     }
// }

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

        // let session_table = file_contents.parse::<toml::Table>()?;
        let session_doc = toml_edit::Document::<String>::parse(file_contents)?;

        // Self::try_from(&session_table)
        Self::try_from(session_doc.as_table())
    }
}

// impl From<&Session> for toml::Table {
//     fn from(value: &Session) -> Self {
//         let mut toml_table = toml::Table::new();

//         if let Some(start_set) = value.get_start_set() {
//             toml_table.insert("start_set".to_string(), Table(toml::Table::from(start_set)));
//         }

//         if let Some(end_set) = value.get_end_set() {
//             toml_table.insert("end_set".to_string(), Table(toml::Table::from(end_set)));
//         }

//         let setblock_table = toml::Table::from(value.get_setblock());
//         for entry in setblock_table.iter() {
//             toml_table.insert(entry.0.clone(), entry.1.clone());
//         }

//         toml_table
//     }
// }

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
    fn get_total_duration(&self) -> Duration {
        let start_duration = match &self.start_set {
            Some(set) => set.get_total_duration(),
            None => Duration::ZERO,
        };

        let end_duration = match &self.end_set {
            Some(set) => set.get_total_duration(),
            None => Duration::ZERO,
        };

        start_duration + self.set_block.get_total_duration() + end_duration
    }
}

struct SessionIter<'a> {
    session: &'a Session,
    idx: usize,
}

impl<'a> Iterator for SessionIter<'a> {
    type Item = &'a Set;

    fn next(&mut self) -> Option<Self::Item> {
        let set = self.session.get_set(self.idx);
        self.idx += 1;
        set
    }
}
