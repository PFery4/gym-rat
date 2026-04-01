use std::fmt::Debug;
use rodio::{MixerDeviceSink, Player, source::{Amplify, SineWave, Source, TakeDuration}};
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
    pub fn new() -> Self {
        // _stream must live as long as the sink
        let handle = rodio::DeviceSinkBuilder::open_default_sink()
                .expect("open default audio stream");
        let player = rodio::Player::connect_new(&handle.mixer());

        Self {
            device_sink_handle: handle,
            player: player,
            tick_sound: TickSound::new(),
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
            AudioEvent::PlaySound => {self.play_sound();}
        }
    }
}
