use serde::Deserialize;
use tokio::time::Duration;

pub mod defaults;
pub mod directories_config;
pub mod sound_config;

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub tick_fps: f64,
    pub ff_rb_duration: Duration,
    pub init_delay_duration: Duration,
    pub sound_config: sound_config::SoundConfig,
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
