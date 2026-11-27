use color_eyre::eyre;
use serde::Deserialize;
use std::{fs, path::Path};
use tokio::time::Duration;
use toml_edit::DocumentMut;

use crate::config::{colour_config, defaults, sound_config};
use crate::serde::deserialize_duration_from_secs;

const CONFIG_FILE_NAME: &str = "config.toml";

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub tick_fps: f64,
    #[serde(deserialize_with = "deserialize_duration_from_secs")]
    pub ff_rb_duration: Duration,
    #[serde(deserialize_with = "deserialize_duration_from_secs")]
    pub init_delay_duration: Duration,
    pub colour_config: colour_config::ColourConfig,
    pub sound_config: sound_config::SoundConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            tick_fps: defaults::event::TICK_FPS,
            ff_rb_duration: defaults::timer::FF_RB_DURATION,
            init_delay_duration: defaults::session::INITIAL_DELAY,
            colour_config: colour_config::ColourConfig::default(),
            sound_config: sound_config::SoundConfig::default(),
        }
    }
}

impl TryFrom<&Path> for AppConfig {
    type Error = eyre::Report;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        let file_contents = fs::read_to_string(value.join(CONFIG_FILE_NAME))?;
        Ok(toml_edit::de::from_str(&file_contents)?)
    }
}

impl From<&AppConfig> for toml_edit::Table {
    fn from(value: &AppConfig) -> Self {
        let mut table = toml_edit::Table::new();
        table.insert("tick_fps", toml_edit::value(value.tick_fps));
        table.insert(
            "ff_rb_duration",
            toml_edit::value(value.ff_rb_duration.as_secs() as i64),
        );
        table.insert(
            "init_delay_duration",
            toml_edit::value(value.init_delay_duration.as_secs() as i64),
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
