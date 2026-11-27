use std::fs;

use color_eyre::eyre;
use crossterm::event::{KeyCode, KeyEvent};

use crate::{
    event::{AppEvent, NewScreenEvent},
    screens::session_select::session_list_widget::{SessionListWidget, SessionListWidgetMode},
};

pub enum SelectScreenEvent {
    UpdateDisplayedSession,
    EnterEditMode,
    AppEvent(AppEvent),
}

fn handle_events_in_delete_session_popup_state(
    session_list_widget: &mut SessionListWidget,
    key_event: KeyEvent,
) -> eyre::Result<()> {
    match (
        key_event.code,
        session_list_widget.get_selected_session_file(),
    ) {
        (KeyCode::Char('d') | KeyCode::Backspace | KeyCode::Delete, Some(session_file)) => {
            fs::remove_file(session_file.file_path())?;
            session_list_widget.update_session_files()?;
        }
        _ => {}
    }
    session_list_widget.state.delete_session_popup = false;
    Ok(())
}

fn handle_events_in_default_session_state(
    session_list_widget: &mut SessionListWidget,
    key_event: KeyEvent,
) -> eyre::Result<Option<SelectScreenEvent>> {
    match key_event.code {
        KeyCode::Char('k') | KeyCode::Up => {
            session_list_widget.select_previous_session_file();
            return Ok(Some(SelectScreenEvent::UpdateDisplayedSession));
        }
        KeyCode::Char('j') | KeyCode::Down => {
            session_list_widget.select_next_session_file();
            return Ok(Some(SelectScreenEvent::UpdateDisplayedSession));
        }
        KeyCode::Char('h') | KeyCode::Left => {
            session_list_widget
                .state
                .default_session_button_state
                .select(None);
            session_list_widget.state.mode = SessionListWidgetMode::default();
            return Ok(Some(SelectScreenEvent::UpdateDisplayedSession));
        }
        KeyCode::Char('l') | KeyCode::Right => {
            return Ok(Some(SelectScreenEvent::EnterEditMode));
        }
        _ => {
            return Ok(None);
        }
    }
}

fn handle_events_in_browse_state(
    session_list_widget: &mut SessionListWidget,
    key_event: KeyEvent,
) -> eyre::Result<Option<SelectScreenEvent>> {
    match key_event.code {
        KeyCode::Char('k') | KeyCode::Up => {
            session_list_widget.select_previous_session_file();
            return Ok(Some(SelectScreenEvent::UpdateDisplayedSession));
        }
        KeyCode::Char('j') | KeyCode::Down => {
            session_list_widget.select_next_session_file();
            return Ok(Some(SelectScreenEvent::UpdateDisplayedSession));
        }
        KeyCode::Char('h') | KeyCode::Left => {
            session_list_widget.state.session_list_state.select(None);
            return Ok(Some(SelectScreenEvent::UpdateDisplayedSession));
        }
        KeyCode::Char('l') | KeyCode::Right => {
            return Ok(Some(SelectScreenEvent::EnterEditMode));
        }
        KeyCode::Char('d') | KeyCode::Backspace | KeyCode::Delete => {
            // show the delete popup to ask for confirmation
            if let Some(_session_index) = session_list_widget.state.session_list_state.selected() {
                session_list_widget.state.delete_session_popup = true;
            }
            return Ok(None);
        }
        KeyCode::Char(' ') | KeyCode::Enter => {
            if let Some(session_file) = session_list_widget.get_selected_session_file() {
                return Ok(Some(SelectScreenEvent::AppEvent(
                    AppEvent::SwitchScreenEvent(NewScreenEvent::TimerFrom(
                        session_file.get_session().clone(),
                    )),
                )));
            }
            return Ok(None);
        }
        _ => {
            return Ok(None);
        }
    }
}

impl<'a> SessionListWidget<'a> {
    pub fn handle_events(
        &mut self,
        key_event: KeyEvent,
    ) -> eyre::Result<Option<SelectScreenEvent>> {
        if let KeyCode::Char('q') | KeyCode::Esc = key_event.code {
            return Ok(Some(SelectScreenEvent::AppEvent(AppEvent::Quit)));
        }

        if self.state.delete_session_popup {
            handle_events_in_delete_session_popup_state(self, key_event)?;
            Ok(None)
        } else {
            match self.state.mode {
                SessionListWidgetMode::BrowseSessionList => {
                    handle_events_in_browse_state(self, key_event)
                }
                SessionListWidgetMode::DefaultSession => {
                    handle_events_in_default_session_state(self, key_event)
                }
            }
        }
    }
}
