use crate::{app::CurrentScreen, event::AppEvent, ui::schedule_selection::ScheduleSelectionScreen};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl ScheduleSelectionScreen {
    pub fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match key_event.code {
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                return Some(AppEvent::Quit);
            }
            KeyCode::Backspace | KeyCode::Esc => {
                return Some(AppEvent::SwitchScreenEvent(CurrentScreen::MainMenu));
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.list_state.select_previous();
            }
            KeyCode::Char('j') | KeyCode::Down => {
                self.list_state.select_next();
            }
            KeyCode::Char(' ') | KeyCode::Enter => {
                let schedule_file = &self.schedule_files[self.list_state.selected()?];
                return Some(AppEvent::SetupScheduleEvent(Some(schedule_file.clone())));
            }
            _ => {}
        }
        None
    }
}
