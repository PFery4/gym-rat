use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::app::{App, CurrentScreen};

pub mod main_menu;
pub mod schedule_selection;
pub mod timer;

impl Widget for &App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.current_screen {
            CurrentScreen::MainMenu => {
                self.main_menu.render(area, buf);
            }
            CurrentScreen::ScheduleSelection => {
                todo!();
            }
            CurrentScreen::Timer => {
                timer::render_timer_screen(area, buf, &self.scheduler, &self.timer);
            }
        }
    }
}
