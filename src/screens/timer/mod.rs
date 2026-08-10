use crate::{
    config::app_config::AppConfig,
    session::{Session, time_period::TimePeriod},
    time::timer::{SimpleCountDownTimer, TimerEvent},
};
use tokio::time::Duration;

pub mod event_handling;
pub mod seven_segment_display;
pub mod ui;

#[derive(Debug)]
pub struct CountDownTimerScreen {
    pub session: Session,
    pub timer: SimpleCountDownTimer,
    pub initial_delay_timer: Option<SimpleCountDownTimer>,
    pub ff_rb_duration: Duration,
    pub show_hints: bool,
}

impl CountDownTimerScreen {
    pub fn new(session: Session, app_config: &AppConfig) -> Self {
        let initial_delay = app_config.init_delay_duration;
        let ff_rb_duration = app_config.ff_rb_duration;

        let timer = SimpleCountDownTimer::new(session.get_total_duration());
        let initial_delay_timer = if initial_delay != Duration::ZERO {
            Some(SimpleCountDownTimer::new(initial_delay))
        } else {
            None
        };
        Self {
            session,
            timer,
            initial_delay_timer,
            ff_rb_duration,
            show_hints: false,
        }
    }

    pub fn tick(&mut self) -> bool {
        // returns true when the timer update causes the session to change to a new active set.
        if let Some(timer) = &mut self.initial_delay_timer {
            if timer.is_over() {
                self.initial_delay_timer = None;
                self.timer.handle_event(TimerEvent::Reset);
                self.timer.handle_event(TimerEvent::Resume);
                true
            } else {
                timer.update();
                false
            }
        } else {
            self.timer.update();
            self.session.update(self.timer.get_elapsed_duration())
        }
    }
}
