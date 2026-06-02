use crate::{
    app::CurrentScreen,
    event::AppEvent,
    screens::{event_handling::EventHandler, session_select::SessionSelectScreen},
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl EventHandler for SessionSelectScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match key_event.code {
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                return Some(AppEvent::Quit);
            }
            KeyCode::Backspace | KeyCode::Esc => {
                return Some(AppEvent::SwitchScreenEvent(CurrentScreen::MainMenu));
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.select_previous();
            }
            KeyCode::Char('j') | KeyCode::Down => {
                self.select_next();
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                // ask the user whether they want to delete the session.
                // If they do, then delete it, if they don't, go back to normal
                todo!()
            }
            KeyCode::Char(' ') | KeyCode::Enter => {
                let session_file = &self.session_files[self.list_state.selected()?];
                return Some(AppEvent::SetupSessionEvent(Some(session_file.clone())));
            }
            _ => {}
        }
        None
    }
}
