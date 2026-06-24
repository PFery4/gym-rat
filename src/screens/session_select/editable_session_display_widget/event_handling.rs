use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    screens::session_select::editable_session_display_widget::{
        NonSetEntry, SessionDisplayWidget, SessionEntry, SetEntry, SetField,
    },
    session::set::Set,
};
use tokio::time::Duration;

pub enum SelectScreenEvent {
    SaveSessionToFile,
    StopEditingSession,
    ToggleHints,
}

impl SessionDisplayWidget {
    pub fn handle_events(&mut self, key_event: KeyEvent) -> Option<SelectScreenEvent> {
        let session_edit_state = self
            .state
            .as_mut()
            .expect("self.state should always be Some(SessionEditState)");
        let buffer = &mut session_edit_state.buffer;

        match buffer {
            // Edit a field
            Some(string) => {
                match key_event.code {
                    // Save a field value
                    KeyCode::Enter => {
                        let session = &mut self.session;

                        match (&session_edit_state.entry, &session_edit_state.field) {
                            (SessionEntry::NonSet(non_set_entry), _) => match non_set_entry {
                                NonSetEntry::Title => {
                                    // TODO: some kind of input validation. Make sure it's a valid file name.

                                    todo!();
                                }
                                NonSetEntry::Repeat => {
                                    // TODO: some kind of input validation.

                                    let repeat_value = string
                                        .parse::<usize>()
                                        .expect("We'll do error handling later");

                                    session.get_mut_setblock().set_repeat(repeat_value);
                                }
                            },
                            (SessionEntry::Set(set_entry), set_field) => {
                                let set_to_modify = match set_entry {
                                    SetEntry::StartSet => {
                                        if let None = session.get_start_set() {
                                            session.set_default_start_set();
                                        }
                                        session.get_mut_start_set().expect("initialized just above")
                                    }
                                    SetEntry::Set(idx) => {
                                        &mut session.get_mut_setblock().get_mut_sets()[*idx]
                                    }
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
                                        // TODO: some kind of input validation

                                        set_to_modify.set_name(string);
                                    }
                                    SetField::Duration => {
                                        // TODO: some kind of input validation, and if we don't get a valid duration,
                                        // prompt the user to try again.

                                        let duration = string
                                            .parse::<u64>()
                                            .expect("we'll do error handling I swear");
                                        let (mm, ss) = (duration / 100, duration % 100);
                                        let secs = mm * 60 + ss;
                                        let duration = Duration::from_secs(secs);
                                        set_to_modify.set_duration(duration);
                                    }
                                }
                            }
                        }
                        *buffer = None;
                        return Some(SelectScreenEvent::SaveSessionToFile);
                    }
                    KeyCode::Backspace => {
                        string.pop();
                    }
                    // Return to field browsing
                    KeyCode::Esc => {
                        *buffer = None;
                    }
                    KeyCode::Char(value) => {
                        string.push(value);
                    }
                    _ => {}
                }
            }
            // Browse fields
            None => {
                match key_event.code {
                    KeyCode::Esc => {
                        self.reset_edit_state();
                        return Some(SelectScreenEvent::StopEditingSession);
                    }
                    KeyCode::Backspace => {
                        if let Some(session_edit_state) = &self.state {
                            if let SessionEntry::Set(set_entry) = &session_edit_state.entry {
                                match set_entry {
                                    SetEntry::StartSet => {
                                        self.session.remove_start_set();
                                    }
                                    SetEntry::Set(idx) => {
                                        self.session.get_mut_setblock().get_mut_sets().remove(*idx);
                                    }
                                    SetEntry::EndSet => {
                                        self.session.remove_end_set();
                                    }
                                    SetEntry::Intermission => {
                                        self.session.get_mut_setblock().remove_intermission();
                                    }
                                }
                            }
                        }
                        return Some(SelectScreenEvent::SaveSessionToFile);
                    }
                    KeyCode::Char('n') => {
                        if let Some(session_edit_state) = &mut self.state {
                            if let SessionEntry::Set(SetEntry::Set(idx)) = &session_edit_state.entry
                            {
                                if key_event.modifiers == KeyModifiers::CONTROL {
                                    // insert above
                                    self.session
                                        .get_mut_setblock()
                                        .get_mut_sets()
                                        .insert(*idx, Set::default());
                                } else {
                                    // insert below
                                    self.session
                                        .get_mut_setblock()
                                        .get_mut_sets()
                                        .insert(*idx + 1, Set::default());
                                    session_edit_state.entry =
                                        SessionEntry::Set(SetEntry::Set(idx + 1));
                                }
                            }
                        }
                        return Some(SelectScreenEvent::SaveSessionToFile);
                    }
                    KeyCode::Char('h') => {
                        return Some(SelectScreenEvent::ToggleHints);
                    }
                    KeyCode::Char('k') | KeyCode::Up => {
                        self.select_previous_entry();
                    }
                    KeyCode::Char('j') | KeyCode::Down => {
                        self.select_next_entry();
                    }
                    KeyCode::Tab => {
                        self.toggle_set_edit_field();
                    }
                    KeyCode::Right if matches!(session_edit_state.field, SetField::Name) => {
                        self.toggle_set_edit_field();
                    }
                    KeyCode::Left if matches!(session_edit_state.field, SetField::Duration) => {
                        self.toggle_set_edit_field();
                    }
                    KeyCode::Char('e') | KeyCode::Enter => {
                        // begin writing into a buffer
                        *buffer = Some(String::default());
                    }
                    _ => {}
                }
            }
        }
        None
    }
}
