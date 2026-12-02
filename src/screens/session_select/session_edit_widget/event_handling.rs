use std::{cmp::min, num::NonZero};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    config::directories_config::DirectoriesConfig,
    screens::session_select::session_edit_widget::{
        ErrorWarning, NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry,
        SetField,
    },
    session::{
        Session, default,
        session_file::SessionFile,
        session_file_handler::{ContainSession, HandleSessionFile},
        session_title::SessionTitle,
        set::Set,
        time_period::NonZeroDuration,
    },
};
use tokio::time::Instant;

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
                            match session.get_mut_setblock().try_remove_set_name(*idx) {
                                Ok(()) => {
                                    session_edit_state.entry =
                                        SessionEntry::NonSet(NonSetEntry::SetName(min(
                                            *idx,
                                            session.get_setblock().get_set_names().len() - 1,
                                        )));
                                }
                                Err(_) => {
                                    *error_warning =
                                        Some((ErrorWarning::NoSetsError, Instant::now()));
                                    // begin writing into a buffer
                                    session_edit_state.buffer = Some(String::default());
                                }
                            }
                        }
                        NonSetEntry::SetDuration => session
                            .get_mut_setblock()
                            .set_set_duration(default::setblock::SET_DURATION),
                        NonSetEntry::Repeat => session
                            .get_mut_setblock()
                            .set_repeat(default::setblock::REPEAT),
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
                        .insert_set_name(*idx, "");
                } else {
                    session_file
                        .get_mut_session()
                        .get_mut_setblock()
                        .insert_set_name(*idx + 1, "");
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
    directories_config: &DirectoriesConfig,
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
                        NonSetEntry::SetDuration => match buffer_content.parse::<NonZero<u64>>() {
                            Ok(secs) => {
                                session
                                    .get_mut_setblock()
                                    .set_set_duration(NonZeroDuration::from_secs(secs));
                                session_edit_state.buffer = None;
                            }
                            _ => {
                                buffer_content.clear();
                                *error_warning =
                                    Some((ErrorWarning::DurationError, Instant::now()));
                            }
                        },
                        NonSetEntry::Repeat => match buffer_content.parse::<NonZero<usize>>() {
                            Ok(repeat_value) => {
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
                    let default_session_file = directories_config.get_default_session_file().ok();

                    let (set_to_modify_access_method, set_getter, default_duration, set_setter): (
                        fn(&mut Session) -> Option<&mut Set>,
                        fn(&Session) -> Option<&Set>,
                        NonZeroDuration,
                        fn(&mut Session, Set),
                    ) = match set_entry {
                        SetEntry::StartSet => (
                            Session::get_mut_start_set,
                            Session::get_start_set,
                            default::start_set::DURATION,
                            Session::set_start_set,
                        ),
                        SetEntry::EndSet => (
                            Session::get_mut_end_set,
                            Session::get_end_set,
                            default::end_set::DURATION,
                            Session::set_end_set,
                        ),
                        SetEntry::Intermission => {
                            fn get_mut_intermission(session: &mut Session) -> Option<&mut Set> {
                                session.get_mut_setblock().get_mut_intermission()
                            }
                            fn get_intermission(session: &Session) -> Option<&Set> {
                                session.get_setblock().get_intermission()
                            }
                            fn set_intermission(session: &mut Session, set: Set) {
                                session.get_mut_setblock().set_intermission(set);
                            }
                            (
                                get_mut_intermission,
                                get_intermission,
                                default::setblock::INTERMISSION_DURATION,
                                set_intermission,
                            )
                        }
                    };

                    if let None = set_getter(session) {
                        let duration = default_session_file
                            .and_then(|file| {
                                set_getter(file.get_session()).map(|set| set.get_duration())
                            })
                            .unwrap_or(default_duration);
                        set_setter(session, Set::new("", duration))
                    }

                    let set_to_modify = set_to_modify_access_method(session)?;

                    match set_field {
                        SetField::Name => {
                            set_to_modify.set_name(buffer_content);
                            session_edit_state.buffer = None;
                        }
                        SetField::Duration => match buffer_content.parse::<NonZero<u64>>() {
                            Ok(seconds) => {
                                set_to_modify.set_duration(NonZeroDuration::from_secs(seconds));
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
                self.config.get_dir_config(),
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
