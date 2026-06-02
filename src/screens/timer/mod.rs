use crate::{session::Session, timer::SimpleCountDownTimer};
use tokio::time::Duration;

pub mod event_handling;
pub mod seven_segment_display;
pub mod ui;

#[derive(Debug)]
pub struct CountDownTimerScreen {
    pub session: Session,
    pub timer: SimpleCountDownTimer,
    pub ff_rb_duration: Duration,
}

impl CountDownTimerScreen {
    pub fn new(session: Session, ff_rb_duration: Duration) -> Self {
        let timer = SimpleCountDownTimer::new(session.get_total_duration());
        Self {
            session,
            timer,
            ff_rb_duration,
        }
    }

    pub fn tick(&mut self) -> bool {
        // returns true when the timer update causes the session to change to a new active set.
        self.timer.update();
        self.session.update(self.timer.get_elapsed_duration())
    }
}
