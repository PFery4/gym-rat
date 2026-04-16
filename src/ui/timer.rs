use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Stylize},
    widgets::{Block, BorderType, Paragraph, Widget},
};
use tokio::time::Duration;

use crate::{scheduler::Scheduler, timer::SimpleCountDownTimer};

#[derive(Debug)]
pub struct CountDownTimerScreen {
    pub scheduler: Scheduler,
    pub timer: SimpleCountDownTimer,
    pub ff_rb_duration: Duration,
}

impl CountDownTimerScreen {
    pub fn new(scheduler: Scheduler, ff_rb_duration: Duration) -> Self {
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

impl Widget for &CountDownTimerScreen {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let block = Block::bordered()
            .title("Simple HIIT timer")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let text = format!(
            "🭮█ █ █ This is a Simple HIIT timer. █ █ █🭬\n\
                Press `Ctrl-C` to stop the application.\n\
                Press `Space` or `p` to pause the timer.\n\
                Press `r` to reset the timer.\n\
                Press left / right to rollback / fastforward the timer by {:?} seconds.\n\n\
                Current Set: {}\n\
                Round: {}/{}\n\
                Time Remaining for this Set: {:?}\n\
                Time since beginning: {:?}\n\
                Time remaining until end: {:?}\n\
                Total session time: {:?}",
            self.ff_rb_duration,
            self.scheduler.get_active_set_name().unwrap_or("END"),
            self.scheduler
                .get_active_set_index()
                .unwrap_or(self.scheduler.get_total_amount_of_sets() - 1)
                + 1,
            self.scheduler.get_total_amount_of_sets(),
            self.scheduler
                .get_remaining_duration_until_next_set()
                .unwrap_or(Duration::ZERO),
            self.timer.get_elapsed_duration(),
            self.timer.get_remaining_duration(),
            self.scheduler.get_total_duration(),
        );

        let paragraph = Paragraph::new(text)
            .block(block)
            .fg(Color::Cyan)
            .bg(Color::Black)
            .centered();

        paragraph.render(area, buf);
    }
}
