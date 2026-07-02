use crate::{
    app::CurrentScreen,
    event::AppEvent,
    screens::{
        event_handling::EventHandler,
        session_select::{
            ScreenState, SessionSelectScreen,
            editable_session_display_widget::event_handling::SelectScreenEvent,
        },
    },
};
use crossterm::event::{KeyCode, KeyEvent};
use std::fs;

impl EventHandler for SessionSelectScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match self.state {
            ScreenState::Default => self.handle_events_in_default_state(key_event),
            ScreenState::DeletePopup => self.handle_events_in_delete_popup_state(key_event),
            ScreenState::SessionEdit => self.handle_events_in_session_edit_state(key_event),
        }
    }
}

impl SessionSelectScreen {
    fn handle_events_in_delete_popup_state(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match key_event.code {
            KeyCode::Char('h') => {
                return Some(AppEvent::ToggleHintsEvent);
            }
            KeyCode::Char('d') => {
                // delete the selected session file
                let session_file_path = &self.session_files[self.list_state.selected().unwrap()];
                fs::remove_file(session_file_path).unwrap();
                self.update_session_files().unwrap();
                if *self.list_state.selected_mut() == Some(self.session_files.len()) {
                    *self.list_state.selected_mut() = Some(self.session_files.len() - 1);
                };
            }
            _ => {}
        }
        self.state = ScreenState::Default;
        None
    }

    fn handle_events_in_default_state(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match key_event.code {
            KeyCode::Char('h') => {
                return Some(AppEvent::ToggleHintsEvent);
            }
            KeyCode::Backspace | KeyCode::Esc => {
                return Some(AppEvent::SwitchScreenEvent(CurrentScreen::MainMenu));
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.select_previous_session();
            }
            KeyCode::Char('j') | KeyCode::Down => {
                self.select_next_session();
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                // show the delete popup to ask for confirmation
                self.state = ScreenState::DeletePopup;
            }
            KeyCode::Char('e') => {
                self.session_display_widget.initiate_edit_state();
                self.state = ScreenState::SessionEdit;
            }
            KeyCode::Char(' ') | KeyCode::Enter => {
                let session_file = &self.session_files[self.list_state.selected()?];
                return Some(AppEvent::SetupSessionEvent(Some(session_file.clone())));
            }
            _ => {}
        }
        None
    }

    fn handle_events_in_session_edit_state(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        if let Some(select_screen_event) = self.session_display_widget.handle_events(key_event) {
            match select_screen_event {
                SelectScreenEvent::SaveSessionToFile => {
                    self.write_session_to_file(self.get_selected_session_file());
                }
                SelectScreenEvent::StopEditingSession => {
                    self.state = ScreenState::Default;
                }
                SelectScreenEvent::ToggleHints => {
                    return Some(AppEvent::ToggleHintsEvent);
                }
                SelectScreenEvent::UpdateSessionTitle(old_title, new_title) => {
                    self.update_session_title(old_title, new_title);
                }
            }
        }
        None
    }
}
