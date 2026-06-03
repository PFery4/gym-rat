use crate::{
    app::{App, CurrentScreen},
    screens::command_hints,
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Clear, Paragraph, StatefulWidget, Widget},
};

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
            CurrentScreen::SessionSelect => {
                let mut list_state = self.session_select_screen.list_state;
                self.session_select_screen
                    .render(area, buf, &mut list_state);
            }
            CurrentScreen::CountDownTimer => {
                self.countdown_timer_screen
                    .as_ref()
                    .expect("Uninstantiated self.countdown_timer_screen!")
                    .render(area, buf);
            }
        }

        if self.show_hints {
            let command_hint_block = Block::default();
            let hint_text = match self.current_screen {
                CurrentScreen::MainMenu => command_hints::MAIN_MENU_HINT,
                CurrentScreen::SessionSelect => command_hints::SESSION_SELECT_HINT,
                CurrentScreen::CountDownTimer => command_hints::TIMER_HINT,
            };
            let text_height =
                hint_text.as_bytes().iter().filter(|&&c| c == b'\n').count() as u16 + 1;
            let bottom_area = Rect::new(0, area.height - text_height, area.width, text_height);

            Clear.render(bottom_area, buf);
            let hint_paragraph = Paragraph::new(hint_text).block(command_hint_block);
            hint_paragraph.render(bottom_area, buf);
        }
    }
}
