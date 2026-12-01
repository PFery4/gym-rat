use crate::session::time_period::TimePeriod;
use color_eyre::eyre::{self, OptionExt};
use tokio::time::Duration;
use toml_edit;

#[derive(Clone, Debug, Default, PartialEq)]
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

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_mut_name(&mut self) -> &mut String {
        &mut self.name
    }

    pub fn get_duration(&self) -> Duration {
        self.duration
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    pub fn set_duration(&mut self, duration: Duration) {
        self.duration = duration;
    }
}

impl TryFrom<&toml_edit::Table> for Set {
    type Error = eyre::Report;

    fn try_from(value: &toml_edit::Table) -> Result<Self, Self::Error> {
        if value.len() != 1 {
            return Err(eyre::eyre!(
                "Table containing Set information should have 1 and only 1 entry: {value:?}"
            ));
        } else {
            let (name, duration) = value
                .iter()
                .next()
                .ok_or_eyre("Table has 1 and only 1 entry.")?;
            let duration = Duration::from_secs(
                duration
                    .as_integer()
                    .ok_or_eyre(format!("Table value is not an integer: {value:?}"))?
                    as u64,
            );

            Ok(Self::new(name, duration))
        }
    }
}

impl From<&Set> for toml_edit::Table {
    fn from(value: &Set) -> Self {
        let mut table = toml_edit::Table::new();
        table.insert(
            value.get_name(),
            toml_edit::value(value.get_duration().as_secs() as i64),
        );
        table
    }
}

impl<'a> From<&'a Set> for &'a str {
    fn from(value: &'a Set) -> Self {
        &value.name
    }
}

impl From<&Set> for Duration {
    fn from(value: &Set) -> Self {
        value.duration
    }
}

impl TimePeriod for Set {
    fn get_total_duration(&self) -> Duration {
        self.duration
    }
}
