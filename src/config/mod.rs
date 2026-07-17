use serde::Deserialize;
use tokio::time::Duration;

pub mod defaults;
pub mod directories_config;

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub tick_fps: f64,
    pub ff_rb_duration: Duration,
    pub init_delay_duration: Duration,
    pub sound_config: SoundConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            tick_fps: defaults::event::TICK_FPS,
            ff_rb_duration: defaults::timer::FF_RB_DURATION,
            init_delay_duration: defaults::session::INITIAL_DELAY,
            sound_config: SoundConfig::default(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SoundConfig {
    pub frequency: f32,
    pub amplitude: f32,
    pub duration: Duration,
}

impl Default for SoundConfig {
    fn default() -> Self {
        Self {
            frequency: defaults::sounds::FREQUENCY,
            amplitude: defaults::sounds::AMPLIFICATION,
            duration: defaults::sounds::DURATION,
        }
    }
}
