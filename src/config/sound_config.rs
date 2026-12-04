use serde::Deserialize;
use tokio::time::Duration;

use crate::serde::deserialize_duration_from_secs_f32;

mod defaults {
    use super::Duration;

    pub const FREQUENCY: f32 = 800.;
    pub const AMPLIFICATION: f32 = 0.25;
    pub const DURATION: Duration = Duration::from_millis(750);
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct SoundConfig {
    pub frequency: f32,
    pub amplification: f32,
    #[serde(deserialize_with = "deserialize_duration_from_secs_f32")]
    pub duration: Duration,
}

impl Default for SoundConfig {
    fn default() -> Self {
        Self {
            frequency: defaults::FREQUENCY,
            amplification: defaults::AMPLIFICATION,
            duration: defaults::DURATION,
        }
    }
}

impl From<&SoundConfig> for toml_edit::Table {
    fn from(value: &SoundConfig) -> Self {
        let mut table = toml_edit::Table::new();

        table.insert(
            "frequency",
            toml_edit::value(
                toml_edit::Value::from(value.frequency as f64)
                    .decorated(" ", "\t\t\t# [Hz], audio signal frequency"),
            ),
        );
        table.insert(
            "amplification",
            toml_edit::value(
                toml_edit::Value::from(value.amplification as f64)
                    .decorated(" ", "\t\t\t# [-], audio signal volume gauge"),
            ),
        );
        table.insert(
            "duration",
            toml_edit::value(
                toml_edit::Value::from(value.duration.as_secs_f32() as f64)
                    .decorated(" ", "\t\t\t\t# [s], audio signal duration"),
            ),
        );
        table
    }
}
