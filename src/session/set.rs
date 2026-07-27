use crate::session::time_period::TimePeriod;
use color_eyre::eyre::{self, OptionExt, eyre};
use tokio::time::Duration;
use toml_edit;

const MAXIMUM_SET_DURATION: Duration = Duration::from_hours(1);

#[derive(Clone, Debug, Default)]
pub struct Set {
    name: String,
    duration: Duration,
}

impl Set {
    pub fn try_new(name: &str, duration: Duration) -> eyre::Result<Self> {
        if duration >= MAXIMUM_SET_DURATION {
            Err(eyre!("Sets cannot last longer than 1 hour"))
        } else {
            Ok(Self {
                name: name.to_string(),
                duration,
            })
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_duration(&self) -> Duration {
        self.duration
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    pub fn set_duration(&mut self, duration: Duration) -> eyre::Result<()> {
        if duration >= MAXIMUM_SET_DURATION {
            return Err(eyre!("Sets cannot last longer than 1 hour"));
        }
        self.duration = duration;
        Ok(())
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

            Self::try_new(name, duration)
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

impl TimePeriod for Set {
    fn get_total_duration(&self) -> Duration {
        self.duration
    }
}
