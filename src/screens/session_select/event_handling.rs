use crate::{
    app::CurrentScreen,
    event::AppEvent,
    screens::{event_handling::EventHandler, session_select::SessionSelectScreen},
};
use crossterm::event::{KeyCode, KeyEvent};
use std::fs;

impl EventHandler for SessionSelectScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        if self.show_session_delete_popup {
            match key_event.code {
                KeyCode::Char('d') => {
                    // delete the selected session file
                    let session_file_path =
                        &self.session_files[self.list_state.selected().unwrap()];
                    fs::remove_file(session_file_path).unwrap();
                    self.update_session_files().unwrap();
                    if *self.list_state.selected_mut() == Some(self.session_files.len()) {
                        *self.list_state.selected_mut() = Some(self.session_files.len() - 1);
                    };
                }
                _ => {}
            }
            self.show_session_delete_popup = false;
        } else {
            match key_event.code {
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
                    // show the delete popup to ask for confirmation
                    self.show_session_delete_popup = true;
                }
                KeyCode::Char(' ') | KeyCode::Enter => {
                    let session_file = &self.session_files[self.list_state.selected()?];
                    return Some(AppEvent::SetupSessionEvent(Some(session_file.clone())));
                }
                _ => {}
            }
        }
        None
    }
}
