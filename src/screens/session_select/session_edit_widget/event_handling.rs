use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    screens::session_select::session_edit_widget::{
        ErrorWarning, NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry,
        SetField,
    },
    session::{
        session_file::SessionFile, session_file_handler::HandleSessionFile,
        session_title::SessionTitle,
    },
};
use tokio::time::{Duration, Instant};

pub enum SelectScreenEvent<'a> {
    SaveSessionFile(&'a Box<dyn HandleSessionFile>),
    StopEditingSession,
}

fn handle_events_in_browse_mode<'a>(
    session_edit_state: &mut SessionEditState,
    session_file: &'a mut Box<dyn HandleSessionFile>,
    key_event: KeyEvent,
    error_warning: &mut Option<(ErrorWarning, Instant)>,
) -> Option<SelectScreenEvent<'a>> {
    match key_event.code {
        KeyCode::Char('q') | KeyCode::Esc => {
            return Some(SelectScreenEvent::StopEditingSession);
        }
        KeyCode::Char('w') => {
            return Some(SelectScreenEvent::SaveSessionFile(session_file));
        }
        KeyCode::Char('s') if key_event.modifiers == KeyModifiers::CONTROL => {
            return Some(SelectScreenEvent::SaveSessionFile(session_file));
        }
        KeyCode::Char('d') | KeyCode::Backspace | KeyCode::Delete => {
            let session = session_file.get_mut_session();
            match &session_edit_state.entry {
                SessionEntry::Set(set_entry) => {
                    match set_entry {
                        SetEntry::StartSet => session.remove_start_set(),
                        SetEntry::EndSet => session.remove_end_set(),
                        SetEntry::Intermission => session.get_mut_setblock().remove_intermission(),
                    };
                }
                SessionEntry::NonSet(nonset_entry) => {
                    match nonset_entry {
                        NonSetEntry::Title => {
                            if let Some(file) =
                                session_file.as_any_mut().downcast_mut::<SessionFile>()
                            {
                                file.set_session_title(SessionTitle::from(""));
                            }
                        }
                        NonSetEntry::SetName(idx) => {
                            if session.get_setblock().get_set_names().len() == 1 {
                                *error_warning = Some((ErrorWarning::NoSetsError, Instant::now()));
                                // begin writing into a buffer
                                session_edit_state.buffer = Some(String::default());
                            } else {
                                session.get_mut_setblock().get_mut_set_names().remove(*idx);
                            }
                        }
                        NonSetEntry::SetDuration => session
                            .get_mut_setblock()
                            .set_set_duration(Duration::from_secs(1)),
                        NonSetEntry::Repeat => session.get_mut_setblock().set_repeat(1),
                    }
                }
            }
        }
        KeyCode::Char('a') | KeyCode::Char('n') => {
            if let SessionEntry::NonSet(NonSetEntry::SetName(idx)) = &session_edit_state.entry {
                if key_event.modifiers == KeyModifiers::CONTROL {
                    session_file
                        .get_mut_session()
                        .get_mut_setblock()
                        .get_mut_set_names()
                        .insert(*idx, String::default());
                } else {
                    session_file
                        .get_mut_session()
                        .get_mut_setblock()
                        .get_mut_set_names()
                        .insert(*idx + 1, String::default());
                    session_edit_state.entry = SessionEntry::NonSet(NonSetEntry::SetName(idx + 1));
                }

                // begin writing into a buffer
                session_edit_state.buffer = Some(String::default());
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            session_edit_state.select_previous_entry(session_file);
        }
        KeyCode::Char('j') | KeyCode::Down => {
            session_edit_state.select_next_entry(session_file);
        }
        KeyCode::Char('h') | KeyCode::Left => match session_edit_state.field {
            SetField::Name => {
                return Some(SelectScreenEvent::StopEditingSession);
            }
            SetField::Duration => {
                session_edit_state.toggle_set_field();
            }
        },
        KeyCode::Char('l') | KeyCode::Right
            if matches!(session_edit_state.field, SetField::Name) =>
        {
            session_edit_state.toggle_set_field();
        }
        KeyCode::Tab => {
            session_edit_state.toggle_set_field();
        }
        KeyCode::Char(' ') | KeyCode::Char('i') | KeyCode::Enter => {
            if let SessionEntry::Set(set_entry) = &session_edit_state.entry {
                if let None = match set_entry {
                    SetEntry::StartSet => session_file.get_session().get_start_set(),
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

fn handle_events_in_edit_mode<'a>(
    session_edit_state: &mut SessionEditState,
    session_file: &mut Box<dyn HandleSessionFile>,
    key_event: KeyEvent,
    error_warning: &mut Option<(ErrorWarning, Instant)>,
) -> Option<SelectScreenEvent<'a>> {
    let buffer_content = session_edit_state.buffer.as_mut()?;

    match key_event.code {
        KeyCode::Enter => {
            // Save a field value
            let session = session_file.get_mut_session();

            match (&session_edit_state.entry, &session_edit_state.field) {
                (SessionEntry::NonSet(non_set_entry), _) => {
                    match non_set_entry {
                        NonSetEntry::Title => {
                            if let Some(file) =
                                session_file.as_any_mut().downcast_mut::<SessionFile>()
                            {
                                let new_title = SessionTitle::from(buffer_content.as_str());
                                file.set_session_title(new_title);
                            }
                            session_edit_state.buffer = None;
                        }
                        NonSetEntry::SetName(idx) => {
                            session
                                .get_mut_setblock()
                                .set_set_name(*idx, buffer_content);
                            session_edit_state.buffer = None;
                        }
                        NonSetEntry::SetDuration => match buffer_content.parse::<u64>() {
                            Ok(secs) if secs != 0 => {
                                session
                                    .get_mut_setblock()
                                    .set_set_duration(Duration::from_secs(secs));
                                session_edit_state.buffer = None;
                            }
                            _ => {
                                buffer_content.clear();
                                *error_warning =
                                    Some((ErrorWarning::DurationError, Instant::now()));
                            }
                        },
                        NonSetEntry::Repeat => match buffer_content.parse::<usize>() {
                            Ok(repeat_value) if repeat_value != 0 => {
                                session.get_mut_setblock().set_repeat(repeat_value);
                                session_edit_state.buffer = None;
                            }
                            _ => {
                                buffer_content.clear();
                                *error_warning = Some((ErrorWarning::RepeatError, Instant::now()));
                            }
                        },
                    };
                    None
                }
                (SessionEntry::Set(set_entry), set_field) => {
                    let set_to_modify = match set_entry {
                        SetEntry::StartSet => {
                            if let None = session.get_start_set() {
                                session.set_default_start_set();
                            }
                            session.get_mut_start_set()?
                        }
                        SetEntry::EndSet => {
                            if let None = session.get_end_set() {
                                session.set_default_end_set();
                            }
                            session.get_mut_end_set()?
                        }
                        SetEntry::Intermission => {
                            if let None = session.get_setblock().get_intermission() {
                                session.get_mut_setblock().set_default_intermission();
                            }
                            session.get_mut_setblock().get_mut_intermission()?
                        }
                    };

                    match set_field {
                        SetField::Name => {
                            set_to_modify.set_name(buffer_content);
                            session_edit_state.buffer = None;
                        }
                        SetField::Duration => match buffer_content.parse::<u64>() {
                            Ok(seconds) if seconds != 0 => {
                                let duration = Duration::from_secs(seconds);
                                set_to_modify.set_duration(duration);
                                session_edit_state.buffer = None;
                            }
                            _ => {
                                buffer_content.clear();
                                *error_warning =
                                    Some((ErrorWarning::DurationError, Instant::now()));
                            }
                        },
                    }
                    None
                }
            }
        }
        KeyCode::Backspace => {
            if buffer_content.len() == 0 {
                // Return to field browsing
                session_edit_state.buffer = None;
            } else {
                buffer_content.pop();
            };
            None
        }
        KeyCode::Esc => {
            // Return to field browsing
            session_edit_state.buffer = None;
            None
        }
        KeyCode::Char(value) => {
            buffer_content.push(value);
            None
        }
        _ => None,
    }
}

impl<'a> SessionEditWidget<'a> {
    pub fn handle_events(&mut self, key_event: KeyEvent) -> Option<SelectScreenEvent<'_>> {
        let session_edit_state = self.state.as_mut()?;

        let session_file = self.session_file.as_mut()?;
        let error_warning = &mut self.error_warning;

        match &mut session_edit_state.buffer {
            // Edit a field
            Some(_) => handle_events_in_edit_mode(
                session_edit_state,
                session_file,
                key_event,
                error_warning,
            ),
            // Browse fields
            None => handle_events_in_browse_mode(
                session_edit_state,
                session_file,
                key_event,
                error_warning,
            ),
        }
    }
}
