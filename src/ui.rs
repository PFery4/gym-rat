use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Stylize},
    widgets::{Block, BorderType, Paragraph, Widget},
};

use crate::{app::App, timer};

impl Widget for &App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title("Simple CountDown Timer")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let text = format!(
            "This is a Simple CountDown Timer.\n\
                Press `Esc`, `Ctrl-C` or `q` to stop the application.\n\
                Press `Space` or `p` to pause the timer.\n\
                Press `r` to reset the timer.\n\
                Press left / right to rollback / fastforward the timer by {:?} seconds.\n\
                Time Remaining: {:?}",
            timer::FF_RB_DURATION, self.timer.get_remaining_duration()
        );

        let paragraph = Paragraph::new(text)
            .block(block)
            .fg(Color::Cyan)
            .bg(Color::Black)
            .centered();

        paragraph.render(area, buf);
    }
}