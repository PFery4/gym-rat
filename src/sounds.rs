use rodio::{source::{Amplify, SineWave, Source, TakeDuration}};
use tokio::time::Duration;


mod default_tick_sound {
    use tokio::time::Duration;

    pub const FREQUENCY: f32 = 800.;
    pub const AMPLIFICATION: f32 = 0.25;
    pub const DURATION: Duration = Duration::from_millis(750);
}

#[derive(Debug)]
pub struct TickSound {
    frequency: f32,
    amplification: f32,
    duration: Duration,
}

impl Default for TickSound {
    fn default() -> Self {
        TickSound { 
            frequency: default_tick_sound::FREQUENCY, 
            amplification: default_tick_sound::AMPLIFICATION, 
            duration: default_tick_sound::DURATION
        }
    }
}

impl TickSound {
    fn new() -> Self {
        Self::default()
    }

    fn sound_source(&self) -> Amplify<TakeDuration<SineWave>> {
    SineWave::new(self.frequency)
        .take_duration(self.duration)
        .amplify(self.amplification)
    }
}

#[derive(Clone, Debug)]
pub enum AudioEvent {
    PlaySound
}

