use tokio::time::{Duration, Instant};

pub fn get_hh_mm_ss(duration: Duration) -> [u64; 3] {
    if duration >= Duration::from_hours(100) {
        panic!("Can't handle durations longer than 100 hours.")
    }
    let secs = duration.as_secs();
    let (hh, mm, ss) = (secs / 3600, (secs / 60) % 60, secs % 60);
    [hh, mm, ss]
}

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
    total_duration: Duration,
    elapsed_duration: Duration,
    is_paused: bool,
}

impl SimpleCountDownTimer {
    // fn get_start_time(&self) -> Instant {self.start_time}
    // fn get_end_time(&self) -> Instant {self.start_time + self.total_duration}
    // fn get_total_duration(&self) -> Duration {self.total_duration}
    pub fn get_elapsed_duration(&self) -> Duration {
        self.elapsed_duration
    }
    pub fn get_remaining_duration(&self) -> Duration {
        self.total_duration.saturating_sub(self.elapsed_duration)
    }

    pub fn new(total_duration: Duration) -> Self {
        Self {
            start_time: Instant::now(),
            total_duration: total_duration,
            elapsed_duration: Duration::ZERO,
            is_paused: true,
        }
    }

    pub fn is_paused(&self) -> bool {
        self.is_paused
    }

    pub fn is_over(&self) -> bool {
        self.elapsed_duration >= self.total_duration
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
        self.elapsed_duration = (self.elapsed_duration + d).min(self.total_duration);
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
                self.elapsed_duration = self.elapsed_duration.min(self.total_duration);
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
