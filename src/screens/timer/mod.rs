use crate::{
    config::app_config::AppConfig,
    session::{
        Session,
        time_period::{NonZeroDuration, TimePeriod},
    },
    time::timer::{SimpleCountDownTimer, TimerEvent},
    ui::colour_scheme::ColourScheme,
};
use tokio::time::Duration;

pub mod event_handling;
pub mod seven_segment_display;
pub mod ui;

fn get_initial_delay_timer(initial_delay: Duration) -> Option<SimpleCountDownTimer> {
    Some(SimpleCountDownTimer::from(NonZeroDuration::new(
        initial_delay,
    )?))
}

#[derive(Debug)]
pub struct CountDownTimerScreen<'a> {
    app_config: &'a AppConfig,
    session: Session,
    timer: SimpleCountDownTimer,
    initial_delay_timer: Option<SimpleCountDownTimer>,
    sets_timestamps_w_inter: Vec<(Duration, Duration)>,
    sets_timestamps_wo_inter: Vec<(Duration, Duration)>,
    colour_scheme: ColourScheme,
}

impl<'a> CountDownTimerScreen<'a> {
    pub fn new(session: Session, app_config: &'a AppConfig, colour_scheme: &ColourScheme) -> Self {
        let timer = SimpleCountDownTimer::from(session.get_total_duration());
        let initial_delay_timer = get_initial_delay_timer(app_config.init_delay_duration);
        let sets_timestamps_w_inter = Self::sets_timestamps(&session, true);
        let sets_timestamps_wo_inter = Self::sets_timestamps(&session, false);

        Self {
            app_config,
            session,
            timer,
            initial_delay_timer,
            sets_timestamps_w_inter,
            sets_timestamps_wo_inter,
            colour_scheme: colour_scheme.clone(),
        }
    }

    fn instantiate_initial_delay_timer(&mut self) {
        self.initial_delay_timer = get_initial_delay_timer(self.app_config.init_delay_duration);
    }

    fn sets_timestamps(
        session: &Session,
        timestamped_intermissions: bool,
    ) -> Vec<(Duration, Duration)> {
        session
            .get_timestamps_iterator(timestamped_intermissions)
            .collect::<Vec<Duration>>()
            .windows(2)
            .map(|timestamps_pair| (timestamps_pair[0], timestamps_pair[1]))
            .collect()
    }

    fn get_current_set_idx(&self, skip_intermissions: bool) -> Option<usize> {
        let elapsed_duration = self.timer.get_elapsed_duration();

        let sets_timestamps = match skip_intermissions {
            true => &self.sets_timestamps_wo_inter,
            false => &self.sets_timestamps_w_inter,
        };

        sets_timestamps
            .iter()
            .position(|(begin, end)| *begin <= elapsed_duration && elapsed_duration < *end)
    }

    fn get_current_timer(&self) -> &SimpleCountDownTimer {
        match &self.initial_delay_timer {
            Some(timer) => timer,
            None => &self.timer,
        }
    }

    fn get_mut_current_timer(&mut self) -> &mut SimpleCountDownTimer {
        match &mut self.initial_delay_timer {
            Some(timer) => timer,
            None => &mut self.timer,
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
            let current_set_idx = self.get_current_set_idx(false);
            self.timer.update();
            self.get_current_set_idx(false) != current_set_idx
        }
    }
}
