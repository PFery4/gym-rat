use serde::Deserialize;
use tokio::time::Duration;

use crate::config::defaults;

#[derive(Clone, Debug, Deserialize)]
pub struct SoundConfig {
    pub frequency: f32,
    pub amplification: f32,
    pub duration: Duration,
}

impl Default for SoundConfig {
    fn default() -> Self {
        Self {
            frequency: defaults::sounds::FREQUENCY,
            amplification: defaults::sounds::AMPLIFICATION,
            duration: defaults::sounds::DURATION,
        }
    }
}
