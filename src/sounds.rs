use crate::config::sound_config::SoundConfig;
use color_eyre::eyre;
use rodio::{
    MixerDeviceSink, Player,
    source::{Amplify, SineWave, Source, TakeDuration},
};
use std::fmt::Debug;
use tokio::time::Duration;

#[derive(Debug)]
pub struct TickSound {
    frequency: f32,
    amplification: f32,
    duration: Duration,
}

impl Default for TickSound {
    fn default() -> Self {
        Self::from(&SoundConfig::default())
    }
}

impl TickSound {
    fn sound_source(&self) -> Amplify<TakeDuration<SineWave>> {
        SineWave::new(self.frequency)
            .take_duration(self.duration)
            .amplify(self.amplification)
    }
}

impl From<&SoundConfig> for TickSound {
    fn from(value: &SoundConfig) -> Self {
        Self {
            frequency: value.frequency,
            amplification: value.amplification,
            duration: value.duration,
        }
    }
}

#[derive(Clone, Debug)]
pub enum AudioEvent {
    PlaySound,
}

pub struct AudioPlayer {
    device_sink_handle: MixerDeviceSink,
    player: Player,
    tick_sound: TickSound,
}

impl Debug for AudioPlayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioPlayer")
            .field("device_sink_handle", &self.device_sink_handle)
            .field("tick_sound", &self.tick_sound)
            .finish()
    }
}

impl AudioPlayer {
    fn play_sound(&self) {
        self.player.append(self.tick_sound.sound_source());

        // // The sound plays in a separate thread. This call will block the current thread until the
        // // player has finished playing all its queued sounds.
        // player.sleep_until_end();
    }

    pub fn handle_event(&self, audio_event: AudioEvent) {
        match audio_event {
            AudioEvent::PlaySound => {
                self.play_sound();
            }
        }
    }
}

impl TryFrom<&SoundConfig> for AudioPlayer {
    type Error = eyre::Report;

    fn try_from(value: &SoundConfig) -> Result<Self, Self::Error> {
        // _stream must live as long as the sink
        let handle = rodio::DeviceSinkBuilder::open_default_sink()?;
        let player = rodio::Player::connect_new(&handle.mixer());

        Ok(Self {
            device_sink_handle: handle,
            player: player,
            tick_sound: TickSound::from(value),
        })
    }
}
