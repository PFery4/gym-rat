use color_eyre::eyre;
use serde::Deserialize;
use std::{fs, path::Path};
use tokio::time::Duration;

use crate::config::{defaults, sound_config};

const CONFIG_FILE_NAME: &str = "config.toml";

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub tick_fps: f64,
    pub ff_rb_duration: Duration,
    pub init_delay_duration: Duration,
    pub sound_config: sound_config::SoundConfig,
}

impl AppConfig {
    pub fn try_new(file_path: &Path) -> eyre::Result<Self> {
        let file_contents = fs::read_to_string(file_path.join(CONFIG_FILE_NAME))?;
        Ok(toml_edit::de::from_str(&file_contents)?)
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            tick_fps: defaults::event::TICK_FPS,
            ff_rb_duration: defaults::timer::FF_RB_DURATION,
            init_delay_duration: defaults::session::INITIAL_DELAY,
            sound_config: sound_config::SoundConfig::default(),
        }
    }
}
