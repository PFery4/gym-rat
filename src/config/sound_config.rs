use serde::Deserialize;
use tokio::time::Duration;

use crate::config::defaults;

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
