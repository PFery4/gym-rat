use color_eyre::eyre::{self, eyre};
use serde::Deserialize;
use std::{fs, path::Path};
use tokio::time::Duration;
use toml_edit::DocumentMut;

use crate::config::{colour_config, sound_config};
use crate::serde::deserialize_duration_from_secs_f32;

mod defaults {
    use super::Duration;

    /// The frequency at which tick events are emitted.
    pub const TICK_FPS: f64 = 30.0;
    pub const INITIAL_DELAY: Duration = Duration::from_secs(5);
    pub const FF_RB_DURATION: Duration = Duration::from_secs(3);
    pub const ERROR_MSG_DISPLAY_DURATION: Duration = Duration::from_secs(5);
}

const CONFIG_FILE_NAME: &str = "config.toml";

pub fn create_default_config_file_if_non_existent(dir_path: &Path) -> eyre::Result<()> {
    let file_path = dir_path.join(CONFIG_FILE_NAME);

    if file_path.exists() {
        Ok(())
    } else {
        fs::write(
            &file_path,
            toml_edit::DocumentMut::from(&AppConfig::default()).to_string(),
        )?;
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub tick_fps: f64,
    #[serde(deserialize_with = "deserialize_duration_from_secs_f32")]
    pub ff_rb_duration: Duration,
    #[serde(deserialize_with = "deserialize_duration_from_secs_f32")]
    pub init_delay_duration: Duration,
    #[serde(deserialize_with = "deserialize_duration_from_secs_f32")]
    pub error_msg_duration: Duration,
    pub colour_config: colour_config::ColourConfig,
    pub sound_config: sound_config::SoundConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            tick_fps: defaults::TICK_FPS,
            ff_rb_duration: defaults::FF_RB_DURATION,
            init_delay_duration: defaults::INITIAL_DELAY,
            error_msg_duration: defaults::ERROR_MSG_DISPLAY_DURATION,
            colour_config: colour_config::ColourConfig::default(),
            sound_config: sound_config::SoundConfig::default(),
        }
    }
}

impl TryFrom<&Path> for AppConfig {
    type Error = eyre::Report;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        let file_path = value.join(CONFIG_FILE_NAME);
        let file_contents = fs::read_to_string(&file_path)?;

        Ok(toml_edit::de::from_str(&file_contents)
            .map_err(|err| eyre!("in config file:\n{:?}\n\n{}", file_path, err))?)
    }
}

impl From<&AppConfig> for toml_edit::Table {
    fn from(value: &AppConfig) -> Self {
        let mut table = toml_edit::Table::new();
        table.insert(
            "tick_fps",
            toml_edit::value(
                toml_edit::Value::from(value.tick_fps)
                    .decorated(" ", "\t\t\t\t# [Hz], screen refresh rate"),
            ),
        );
        table.insert(
            "ff_rb_duration",
            toml_edit::value(
                toml_edit::Value::from(value.ff_rb_duration.as_secs_f32() as f64)
                    .decorated(" ", "\t\t\t# [s], fast-forward / roll back duration"),
            ),
        );
        table.insert(
            "init_delay_duration",
            toml_edit::value(
                toml_edit::Value::from(value.init_delay_duration.as_secs_f32() as f64)
                    .decorated(" ", "\t\t# [s], initial delay before starting a session"),
            ),
        );
        table.insert(
            "error_msg_duration",
            toml_edit::value(
                toml_edit::Value::from(value.error_msg_duration.as_secs_f32() as f64)
                    .decorated(" ", "\t\t# [s], duration of error warnings"),
            ),
        );
        table.insert(
            "colour_config",
            toml_edit::Item::Table(toml_edit::Table::from(&value.colour_config)),
        );
        table.insert(
            "sound_config",
            toml_edit::Item::Table(toml_edit::Table::from(&value.sound_config)),
        );
        table
    }
}

impl From<&AppConfig> for toml_edit::DocumentMut {
    fn from(value: &AppConfig) -> Self {
        DocumentMut::from(toml_edit::Table::from(value))
    }
}
