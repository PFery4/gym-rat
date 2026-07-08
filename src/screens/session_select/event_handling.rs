use crate::{
    app::CurrentScreen,
    event::AppEvent,
    screens::{
        event_handling::EventHandler,
        session_select::{
            ScreenState, SessionSelectScreen,
            editable_session_display_widget::{
                event_handling::SelectScreenEvent, input_parsing::title::SessionTitle,
            },
        },
    },
    session::{Session, session_file},
};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::widgets::ListState;
use std::fs;

impl EventHandler for SessionSelectScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match self.state {
            ScreenState::Default => self.handle_events_in_default_state(key_event),
            ScreenState::DeletePopup => self.handle_events_in_delete_popup_state(key_event),
            ScreenState::NewSessionPopup(_) => {
                self.handle_events_in_new_session_popup_state(key_event)
            }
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
                let selected_idx = self.list_state.selected()?;
                let session_file_path = self.session_files[selected_idx].as_path();

                fs::remove_file(session_file_path);
                self.update_session_files();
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
                self.list_state = ListState::default();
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
            KeyCode::Char('n') => {
                // show a popup asking for the user to name their new Session
                self.state = ScreenState::NewSessionPopup(String::new());
            }
            KeyCode::Char(' ') | KeyCode::Enter => {
                let session_file = &self.session_files[self.list_state.selected()?];
                return Some(AppEvent::SetupSessionEvent(Some(session_file.clone())));
            }
            _ => {}
        }
        None
    }

    fn handle_events_in_new_session_popup_state(
        &mut self,
        key_event: KeyEvent,
    ) -> Option<AppEvent> {
        let ScreenState::NewSessionPopup(string_buffer) = &mut self.state else {
            return None;
        };

        match key_event.code {
            KeyCode::Char(char) => {
                string_buffer.push(char);
            }
            KeyCode::Backspace => {
                string_buffer.pop();
            }
            KeyCode::Enter => {
                let session_title = SessionTitle::new(&string_buffer)
                    .expect("todo: if invalid title, prompt the user to try again.");

                self.session_display_widget.set_file_path(Some(
                    session_file::get_file_path(session_title.get_value())
                        .expect("Failed to get file path")
                        .as_path(),
                ));

                // instantiate a default session
                let default_session = Session::try_default().expect("todo: fix this");
                self.session_display_widget.set_session(default_session);

                // initiate the edit state
                self.session_display_widget.initiate_edit_state();

                // begin editing this file
                self.state = ScreenState::SessionEdit;
            }
            KeyCode::Esc => {
                self.state = ScreenState::Default;
            }
            _ => {}
        }
        None
    }

    fn handle_events_in_session_edit_state(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        if let Some(select_screen_event) = self.session_display_widget.handle_events(key_event) {
            match select_screen_event {
                SelectScreenEvent::SaveSessionToFile => {
                    self.write_session_to_file(self.get_selected_session_file()?);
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
