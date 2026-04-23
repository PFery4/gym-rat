use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{StatefulWidget, Widget},
};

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
                self.main_menu_screen.render(area, buf);
            }
            CurrentScreen::ScheduleSelection => {
                let mut list_state = self.schedule_select_screen.list_state;
                self.schedule_select_screen
                    .render(area, buf, &mut list_state);
            }
            CurrentScreen::CountDownTimer => {
                self.countdown_timer_screen
                    .as_ref()
                    .expect("Uninstantiated self.countdown_timer_screen!")
                    .render(area, buf);
            }
        }
    }
}
