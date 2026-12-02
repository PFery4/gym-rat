use tokio::time::{Duration, Instant};

use crate::session::time_period::NonZeroDuration;

#[derive(Clone, Debug)]
pub enum TimerEvent {
    /// Timer related events.
    Pause,
    Resume,
    Reset,
    FastForward(Duration),
    RollBack(Duration),
}

#[derive(Debug)]
pub struct SimpleCountDownTimer {
    start_time: Instant,
    total_duration: NonZeroDuration,
    elapsed_duration: Duration,
    is_paused: bool,
}

impl SimpleCountDownTimer {
    pub fn get_elapsed_duration(&self) -> Duration {
        self.elapsed_duration
    }

    pub fn get_remaining_duration(&self) -> Duration {
        Duration::from(self.total_duration).saturating_sub(self.elapsed_duration)
    }

    pub fn is_paused(&self) -> bool {
        self.is_paused
    }

    pub fn is_over(&self) -> bool {
        self.elapsed_duration >= Duration::from(self.total_duration)
    }

    fn pause(&mut self) {
        self.is_paused = true;
    }

    fn resume(&mut self) {
        self.is_paused = false;
        self.set_start_time_from_elapsed_duration();
    }

    fn reset(&mut self) {
        self.start_time = Instant::now();
        self.elapsed_duration = Duration::ZERO;
    }

    fn fast_forward(&mut self, d: Duration) {
        self.elapsed_duration =
            (self.elapsed_duration + d).min(Duration::from(self.total_duration));
        self.set_start_time_from_elapsed_duration();
    }

    fn roll_back(&mut self, d: Duration) {
        self.elapsed_duration = self.elapsed_duration.saturating_sub(d);
        self.set_start_time_from_elapsed_duration();
    }

    fn set_start_time_from_elapsed_duration(&mut self) {
        self.start_time = Instant::now() - self.elapsed_duration;
    }

    fn set_elapsed_duration_from_start_time(&mut self) {
        self.elapsed_duration = self.start_time.elapsed();
    }

    pub fn update(&mut self) {
        if !self.is_over() {
            if !self.is_paused() {
                self.set_elapsed_duration_from_start_time();
                self.elapsed_duration = self
                    .elapsed_duration
                    .min(Duration::from(self.total_duration));
            }
        } else {
            self.pause();
        }
    }

    pub fn handle_event(&mut self, timer_event: TimerEvent) {
        match timer_event {
            TimerEvent::Pause => {
                self.pause();
            }
            TimerEvent::Resume => {
                self.resume();
            }
            TimerEvent::Reset => {
                self.reset();
            }
            TimerEvent::FastForward(d) => {
                self.fast_forward(d);
            }
            TimerEvent::RollBack(d) => {
                self.roll_back(d);
            }
        }
    }
}

impl From<NonZeroDuration> for SimpleCountDownTimer {
    fn from(value: NonZeroDuration) -> Self {
        Self {
            start_time: Instant::now(),
            total_duration: value,
            elapsed_duration: Duration::ZERO,
            is_paused: true,
        }
    }
}
