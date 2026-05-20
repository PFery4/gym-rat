use crate::{session::Session, timer::SimpleCountDownTimer};
use tokio::time::Duration;

pub mod events;
pub mod ui;

#[derive(Debug)]
pub struct CountDownTimerScreen {
    pub scheduler: Session,
    pub timer: SimpleCountDownTimer,
    pub ff_rb_duration: Duration,
}

impl CountDownTimerScreen {
    pub fn new(scheduler: Session, ff_rb_duration: Duration) -> Self {
        let timer = SimpleCountDownTimer::new(scheduler.get_total_duration());
        Self {
            scheduler,
            timer,
            ff_rb_duration,
        }
    }

    pub fn tick(&mut self) -> bool {
        // returns true when the timer update causes the scheduler to change to a new active set.
        self.timer.update();
        self.scheduler.update(self.timer.get_elapsed_duration())
    }
}
