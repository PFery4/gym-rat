use crate::config::sound_config::SoundConfig;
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
        Self::new(&SoundConfig::default())
    }
}

impl TickSound {
    fn new(sound_config: &SoundConfig) -> Self {
        Self {
            frequency: sound_config.frequency,
            amplification: sound_config.amplification,
            duration: sound_config.duration,
        }
    }

    fn sound_source(&self) -> Amplify<TakeDuration<SineWave>> {
        SineWave::new(self.frequency)
            .take_duration(self.duration)
            .amplify(self.amplification)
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
    pub fn new(sound_config: &SoundConfig) -> Self {
        // _stream must live as long as the sink
        let handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        let player = rodio::Player::connect_new(&handle.mixer());

        Self {
            device_sink_handle: handle,
            player: player,
            tick_sound: TickSound::new(sound_config),
        }
    }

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
