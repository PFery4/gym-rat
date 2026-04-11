use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Stylize},
    widgets::{Block, BorderType, Paragraph, Widget},
};
use tokio::time::Duration;

use crate::{config::defaults, scheduler::Scheduler, timer::SimpleCountDownTimer};

pub fn render_timer_screen(
    area: Rect,
    buf: &mut Buffer,
    scheduler: &Scheduler,
    timer: &SimpleCountDownTimer,
) {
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
        defaults::timer::FF_RB_DURATION,
        scheduler.get_active_set_name().unwrap_or("END"),
        scheduler
            .get_active_set_index()
            .unwrap_or(scheduler.get_total_amount_of_sets() - 1)
            + 1,
        scheduler.get_total_amount_of_sets(),
        scheduler
            .get_remaining_duration_until_next_set()
            .unwrap_or(Duration::ZERO),
        timer.get_elapsed_duration(),
        timer.get_remaining_duration(),
        scheduler.get_total_duration(),
    );

    let paragraph = Paragraph::new(text)
        .block(block)
        .fg(Color::Cyan)
        .bg(Color::Black)
        .centered();

    paragraph.render(area, buf);
}
