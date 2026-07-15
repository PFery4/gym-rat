use crate::session::{set::Set, time_period::TimePeriod};
use color_eyre::eyre::{self, OptionExt};
use tokio::time::Duration;
// use toml::Value::{Array, Integer, Table};
use toml_edit;

#[derive(Debug)]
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

    pub fn get_set(&self, idx: usize) -> Option<&Set> {
        if idx >= self.get_total_amount_of_sets() {
            return None;
        }
        match &self.intermission {
            Some(set) => {
                if idx % 2 == 0 {
                    return self.sets.get((idx / 2) % self.sets.len());
                } else {
                    return Some(set);
                }
            }
            None => self.sets.get(idx % self.sets.len()),
        }
    }

    pub fn get_total_amount_of_sets(&self) -> usize {
        let intermissions_count = match &self.intermission {
            Some(_) => (self.sets.len() * self.repeat) - 1,
            None => 0,
        };

        self.sets.len() * self.repeat + intermissions_count
    }

    pub fn set_repeat(&mut self, repeat: usize) {
        self.repeat = repeat;
    }
}

// impl TryFrom<&toml::Table> for SetBlock {
//     type Error = eyre::Report;

//     fn try_from(value: &toml::Table) -> Result<Self, Self::Error> {
//         let sets: Result<Vec<Set>, _> = match value.get("sets") {
//             Some(Array(sets_vec)) => sets_vec
//                 .iter()
//                 .map(|val| match val {
//                     Table(tab) => Set::try_from(tab),
//                     _ => Err(eyre::eyre!(
//                         "Every entry inside the 'sets' Array must be a Table."
//                     )),
//                 })
//                 .collect(),
//             _ => {
//                 return Err(eyre::eyre!(
//                     "Table must contain an Array of Tables named 'sets'."
//                 ));
//             }
//         };

//         let repeat = match value.get("repeat") {
//             Some(Integer(rep)) => *rep as usize,
//             _ => 1,
//         };

//         let intermission = match value.get("intermission") {
//             Some(Table(inter)) => Some(Set::try_from(inter)?),
//             _ => None,
//         };

//         Ok(Self::new(sets?, repeat, intermission))
//     }
// }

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

        // let repeat = match value.get("repeat") {
        //     Some(toml_edit::Item::Value(toml_edit::Value::Integer(rep))) => *rep.value() as usize,
        //     _ => 1,
        // };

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

// impl From<&SetBlock> for toml::Table {
//     fn from(value: &SetBlock) -> Self {
//         let mut toml_table = toml::Table::new();

//         if value.get_repeat() > 1 {
//             toml_table.insert("repeat".to_string(), Integer(value.get_repeat() as i64));
//         }

//         if let Some(intermission_set) = value.get_intermission() {
//             toml_table.insert(
//                 "intermission".to_string(),
//                 Table(toml::Table::from(intermission_set)),
//             );
//         }

//         let sets_array = value.get_sets().iter().map(|set| Table(toml::Table::from(set))).collect();

//         toml_table.insert("sets".to_string(), Array(sets_array));

//         toml_table
//     }
// }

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
                intermission.get_total_duration() * ((self.sets.len() * self.repeat) - 1) as u32
            }
            None => Duration::ZERO,
        };
        sets_total_duration + intermissions_total_duration
    }
}
