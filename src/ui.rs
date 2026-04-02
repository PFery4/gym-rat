use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Stylize},
    widgets::{Block, BorderType, Paragraph, Widget},
};
use tokio::time::Duration;

use crate::{app::App, config::defaults};

impl Widget for &App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title("Simple HIIT timer")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let text = format!(
            "This is a Simple HIIT timer.\n\
                Press `Esc`, `Ctrl-C` or `q` to stop the application.\n\
                Press `Space` or `p` to pause the timer.\n\
                Press `r` to reset the timer.\n\
                Press left / right to rollback / fastforward the timer by {:?} seconds.\n\n\
                Current Set: {}\n\
                Round: {}/{}\n\
                Time Remaining for this Set: {:?}\n\
                Time since beginning: {:?}\n\
                Time remaining until end: {:?}\n\
                Total session time: {:?}",
            defaults::timer::FF_RB_DURATION, 
            self.scheduler.get_active_set_name().unwrap_or("END"),
            self.scheduler.get_active_set_index().unwrap_or(self.scheduler.get_total_amount_of_sets() - 1) + 1,
            self.scheduler.get_total_amount_of_sets(),
            self.scheduler.get_remaining_duration_until_next_set().unwrap_or(Duration::ZERO),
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