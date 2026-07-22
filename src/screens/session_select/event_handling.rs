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
    session::Session,
};
use color_eyre::eyre::{self, Ok};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::widgets::ListState;
use std::fs;

fn handle_events_in_delete_popup_state(
    session_select_screen: &mut SessionSelectScreen,
    key_event: KeyEvent,
) -> eyre::Result<()> {
    match (
        key_event.code,
        session_select_screen.get_selected_session_file(),
    ) {
        (KeyCode::Char('d'), Some(session_file_path)) => {
            fs::remove_file(session_file_path)?;
            session_select_screen.update_session_files()?;
        }
        _ => {}
    }
    session_select_screen.state = ScreenState::Default;
    Ok(())
}

fn handle_events_in_default_state(
    session_select_screen: &mut SessionSelectScreen,
    key_event: KeyEvent,
) -> eyre::Result<Option<AppEvent>> {
    match key_event.code {
        KeyCode::Backspace | KeyCode::Esc => {
            session_select_screen.list_state = ListState::default();
            return Ok(Some(AppEvent::SwitchScreenEvent(CurrentScreen::MainMenu)));
        }
        KeyCode::Char('k') | KeyCode::Up => {
            session_select_screen.select_previous_session();
            session_select_screen.update_session_display_widget()?;
            return Ok(None);
        }
        KeyCode::Char('j') | KeyCode::Down => {
            session_select_screen.select_next_session();
            session_select_screen.update_session_display_widget()?;
            return Ok(None);
        }
        KeyCode::Char('h') | KeyCode::Left => {
            session_select_screen.list_state.select(None);
            return Ok(None);
        }
        KeyCode::Char('l') | KeyCode::Right => {
            if let None = session_select_screen.list_state.selected() {
                session_select_screen.session_display_widget.set_session(
                    Session::try_from_file_otherwise_default(
                        &session_select_screen.default_session_file,
                    ),
                );
            }

            session_select_screen
                .session_display_widget
                .initiate_edit_state();
            session_select_screen.state = ScreenState::SessionEdit;
            return Ok(None);
        }
        KeyCode::Char('d') | KeyCode::Delete => {
            // show the delete popup to ask for confirmation
            if let Some(_session_index) = session_select_screen.list_state.selected() {
                session_select_screen.state = ScreenState::DeletePopup;
            }
            return Ok(None);
        }
        KeyCode::Char(' ') | KeyCode::Enter => {
            if let Some(session_file) = session_select_screen.get_selected_session_file() {
                return Ok(Some(AppEvent::SetupSessionEvent(Some(
                    session_file.to_path_buf(),
                ))));
            }
            return Ok(None);
        }
        _ => {
            return Ok(None);
        }
    }
}

fn handle_events_in_session_edit_state(
    session_select_screen: &mut SessionSelectScreen,
    key_event: KeyEvent,
) -> eyre::Result<()> {
    if let Some(select_screen_event) = session_select_screen
        .session_display_widget
        .handle_events(key_event)
    {
        match select_screen_event {
            SelectScreenEvent::SaveSessionToFile => {
                session_select_screen.save_session_to_file()?;
                return Ok(());
            }
            SelectScreenEvent::StopEditingSession => {
                session_select_screen.state = ScreenState::Default;

                let selected_file_path = session_select_screen
                    .get_selected_session_file()
                    .map(|file_path| file_path.to_path_buf());
                match selected_file_path {
                    Some(file_path) => {
                        session_select_screen
                            .session_display_widget
                            .load_session_file(&file_path)?;
                    }
                    None => {
                        session_select_screen.session_display_widget.reset_title();
                        session_select_screen.session_display_widget.reset_session();
                    }
                }
                session_select_screen
                    .session_display_widget
                    .reset_edit_state();
                return Ok(());
            }
        }
    }
    Ok(())
}

impl EventHandler for SessionSelectScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> eyre::Result<Option<AppEvent>> {
        match self.state {
            ScreenState::Default => handle_events_in_default_state(self, key_event),
            ScreenState::DeletePopup => {
                handle_events_in_delete_popup_state(self, key_event)?;
                return Ok(None);
            }
            ScreenState::SessionEdit => {
                handle_events_in_session_edit_state(self, key_event)?;
                return Ok(None);
            }
        }
    }
}
