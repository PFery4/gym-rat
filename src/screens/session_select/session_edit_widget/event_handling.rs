use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    screens::session_select::session_edit_widget::{
        ErrorWarning, NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry,
        SetField,
    },
    session::{
        session_file::{SessionFile, SessionFileID},
        session_file_handler::SessionContainer,
        session_title::SessionTitle,
        set::Set,
    },
};
use tokio::time::Duration;

pub enum SelectScreenEvent<'a> {
    SaveSessionFile(&'a SessionFile),
    StopEditingSession,
}

fn handle_events_in_browse_mode<'a>(
    session_edit_state: &mut SessionEditState,
    session_file: &'a mut SessionFile,
    key_event: KeyEvent,
) -> Option<SelectScreenEvent<'a>> {
    match key_event.code {
        KeyCode::Esc => {
            return Some(SelectScreenEvent::StopEditingSession);
        }
        KeyCode::Char('s') if key_event.modifiers == KeyModifiers::CONTROL => {
            return Some(SelectScreenEvent::SaveSessionFile(session_file));
        }
        KeyCode::Backspace => {
            if let SessionEntry::Set(set_entry) = &session_edit_state.entry {
                let session = session_file.get_mut_session();
                match set_entry {
                    SetEntry::StartSet => {
                        session.remove_start_set();
                    }
                    SetEntry::Set(idx) => {
                        session.get_mut_setblock().get_mut_sets().remove(*idx);
                    }
                    SetEntry::EndSet => {
                        session.remove_end_set();
                    }
                    SetEntry::Intermission => {
                        session.get_mut_setblock().remove_intermission();
                    }
                }
            }
        }
        KeyCode::Char('n') => {
            if let SessionEntry::Set(SetEntry::Set(idx)) = &session_edit_state.entry {
                if key_event.modifiers == KeyModifiers::CONTROL {
                    session_file
                        .get_mut_session()
                        .get_mut_setblock()
                        .get_mut_sets()
                        .insert(*idx, Set::default());
                } else {
                    session_file
                        .get_mut_session()
                        .get_mut_setblock()
                        .get_mut_sets()
                        .insert(*idx + 1, Set::default());
                    session_edit_state.entry = SessionEntry::Set(SetEntry::Set(idx + 1));
                }
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            session_edit_state.select_previous_entry(session_file);
        }
        KeyCode::Char('j') | KeyCode::Down => {
            session_edit_state.select_next_entry(session_file);
        }
        KeyCode::Tab => {
            session_edit_state.toggle_set_field();
        }
        KeyCode::Right if matches!(session_edit_state.field, SetField::Name) => {
            session_edit_state.toggle_set_field();
        }
        KeyCode::Left => match session_edit_state.field {
            SetField::Name => {
                return Some(SelectScreenEvent::StopEditingSession);
            }
            SetField::Duration => {
                session_edit_state.toggle_set_field();
            }
        },
        KeyCode::Char('e') | KeyCode::Enter => {
            if let SessionEntry::Set(set_entry) = &session_edit_state.entry {
                if let None = match set_entry {
                    SetEntry::StartSet => session_file.get_session().get_start_set(),
                    SetEntry::Set(idx) => session_file
                        .get_session()
                        .get_setblock()
                        .get_set(*idx, true),
                    SetEntry::Intermission => {
                        session_file.get_session().get_setblock().get_intermission()
                    }
                    SetEntry::EndSet => session_file.get_session().get_end_set(),
                } {
                    session_edit_state.field = SetField::Name;
                };
            };
            // begin writing into a buffer
            session_edit_state.buffer = Some(String::default());
        }
        _ => {}
    }
    return None;
}

fn handle_events_in_edit_mode(
    session_edit_state: &mut SessionEditState,
    session_file: &mut SessionFile,
    error_warning: &mut Option<ErrorWarning>,
    key_event: KeyEvent,
) {
    let buffer_content = session_edit_state.buffer.as_mut().expect(
        "this function only ever gets called with an initialized buffer for session_edit_state",
    );

    match key_event.code {
        // Save a field value
        KeyCode::Enter => {
            let session = session_file.get_mut_session();

            match (&session_edit_state.entry, &session_edit_state.field) {
                (SessionEntry::NonSet(non_set_entry), _) => match non_set_entry {
                    NonSetEntry::Title => {
                        if let SessionFileID::CustomSessionFile(session_title) =
                            session_file.get_mut_id()
                        {
                            let new_title = SessionTitle::from(buffer_content.as_str());
                            *session_title = new_title;
                        }
                        session_edit_state.buffer = None;
                    }
                    NonSetEntry::Repeat => match buffer_content.parse::<usize>() {
                        Ok(repeat_value) => {
                            session.get_mut_setblock().set_repeat(repeat_value);
                            *error_warning = None;
                            session_edit_state.buffer = None;
                        }
                        Err(_e) => {
                            buffer_content.clear();
                            *error_warning = Some(ErrorWarning::RepeatError);
                        }
                    },
                },
                (SessionEntry::Set(set_entry), set_field) => {
                    let set_to_modify = match set_entry {
                        SetEntry::StartSet => {
                            if let None = session.get_start_set() {
                                session.set_default_start_set();
                            }
                            session.get_mut_start_set().expect("initialized just above")
                        }
                        SetEntry::Set(idx) => &mut session.get_mut_setblock().get_mut_sets()[*idx],
                        SetEntry::EndSet => {
                            if let None = session.get_end_set() {
                                session.set_default_end_set();
                            }
                            session.get_mut_end_set().expect("initialized just above")
                        }
                        SetEntry::Intermission => {
                            if let None = session.get_setblock().get_intermission() {
                                session.get_mut_setblock().set_default_intermission();
                            }
                            session
                                .get_mut_setblock()
                                .get_mut_intermission()
                                .expect("initialized just above")
                        }
                    };

                    match set_field {
                        SetField::Name => {
                            set_to_modify.set_name(buffer_content);
                            session_edit_state.buffer = None;
                        }
                        SetField::Duration => match buffer_content.parse::<u64>() {
                            Ok(seconds) => {
                                let duration = Duration::from_secs(seconds);
                                set_to_modify.set_duration(duration);
                                *error_warning = None;
                                session_edit_state.buffer = None;
                            }
                            Err(_e) => {
                                buffer_content.clear();
                                *error_warning = Some(ErrorWarning::DurationError);
                            }
                        },
                    }
                }
            }
        }
        KeyCode::Backspace => {
            buffer_content.pop();
        }
        // Return to field browsing
        KeyCode::Esc => {
            *error_warning = None;
            session_edit_state.buffer = None;
        }
        KeyCode::Char(value) => {
            buffer_content.push(value);
        }
        _ => {}
    }
}

impl SessionEditWidget {
    pub fn handle_events(&mut self, key_event: KeyEvent) -> Option<SelectScreenEvent<'_>> {
        let session_edit_state = self.state.as_mut()?;

        let session_file = self.session_file.as_mut()?;

        match &mut session_edit_state.buffer {
            // Edit a field
            Some(_) => {
                let error_warning = &mut self.show_error_warning;
                handle_events_in_edit_mode(
                    session_edit_state,
                    session_file,
                    error_warning,
                    key_event,
                );
                None
            }
            // Browse fields
            None => {
                let out_event =
                    handle_events_in_browse_mode(session_edit_state, session_file, key_event);
                out_event
            }
        }
    }
}
