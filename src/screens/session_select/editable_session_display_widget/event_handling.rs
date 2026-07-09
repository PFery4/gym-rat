use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    screens::session_select::editable_session_display_widget::{
        NonSetEntry, SessionDisplayWidget, SessionEntry, SetEntry, SetField,
        input_parsing::title::SessionTitle,
    },
    session::set::Set,
};
use tokio::time::Duration;

pub enum SelectScreenEvent {
    SaveSessionToFile,
    StopEditingSession,
    UpdateSessionTitle(Option<String>, SessionTitle),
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
                        let session = self
                            .session
                            .as_mut()
                            .expect("self.session should always be initialized");

                        match (&session_edit_state.entry, &session_edit_state.field) {
                            (SessionEntry::NonSet(non_set_entry), _) => match non_set_entry {
                                NonSetEntry::Title => {
                                    let new_title = SessionTitle::try_from(string.as_str())
                                        .expect("todo: replace this with a loop that exits upon a correct title.");
                                    *buffer = None;
                                    return Some(SelectScreenEvent::UpdateSessionTitle(
                                        self.get_title().map(|elem| elem.get_value().to_string()),
                                        new_title,
                                    ));
                                }
                                NonSetEntry::Repeat => {
                                    let repeat_value = string
                                        .parse::<usize>()
                                        .expect("todo: replace this with a loop that exits upon a correct title.");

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
                                        set_to_modify.set_name(string);
                                    }
                                    SetField::Duration => {
                                        let duration = string
                                            .parse::<u64>()
                                            .expect("todo: replace this with a loop that exits upon a correct title.");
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
                    KeyCode::Char('s') if key_event.modifiers == KeyModifiers::CONTROL => {
                        return Some(SelectScreenEvent::SaveSessionToFile);
                    }
                    KeyCode::Backspace => {
                        if let Some(session_edit_state) = &self.state {
                            if let SessionEntry::Set(set_entry) = &session_edit_state.entry {
                                let session = self
                                    .session
                                    .as_mut()
                                    .expect("self.session should always be initialized");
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
                    }
                    KeyCode::Char('n') => {
                        if let Some(session_edit_state) = &mut self.state {
                            if let SessionEntry::Set(SetEntry::Set(idx)) = &session_edit_state.entry
                            {
                                if key_event.modifiers == KeyModifiers::CONTROL {
                                    // insert above
                                    self.session
                                        .as_mut()
                                        .expect("self.session should always be initialized")
                                        .get_mut_setblock()
                                        .get_mut_sets()
                                        .insert(*idx, Set::default());
                                } else {
                                    // insert below
                                    self.session
                                        .as_mut()
                                        .expect("self.session should always be initialized")
                                        .get_mut_setblock()
                                        .get_mut_sets()
                                        .insert(*idx + 1, Set::default());
                                    session_edit_state.entry =
                                        SessionEntry::Set(SetEntry::Set(idx + 1));
                                }
                            }
                        }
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
                    KeyCode::Left => match session_edit_state.field {
                        SetField::Name => {
                            self.reset_edit_state();
                            return Some(SelectScreenEvent::StopEditingSession);
                        }
                        SetField::Duration => {
                            self.toggle_set_edit_field();
                        }
                    },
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
