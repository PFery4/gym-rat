use crate::session::session_file::SessionFile;

pub mod event_handling;
pub mod ui;

#[derive(Debug)]
pub enum SetField {
    Name,
    Duration,
}

#[derive(Debug)]
pub enum SetEntry {
    StartSet,
    EndSet,
    Set(usize),
    Intermission,
}

#[derive(Debug)]
pub enum NonSetEntry {
    Title,
    Repeat,
}

#[derive(Debug)]
pub enum SessionEntry {
    Set(SetEntry),
    NonSet(NonSetEntry),
}

#[derive(Debug)]
pub struct SessionEditState {
    entry: SessionEntry,
    field: SetField,
    buffer: Option<String>,
}

impl Default for SessionEditState {
    fn default() -> Self {
        Self {
            entry: SessionEntry::NonSet(NonSetEntry::Title),
            field: SetField::Name,
            buffer: None,
        }
    }
}

#[derive(Debug, Default)]
pub struct SessionDisplayWidget {
    session_file: Option<SessionFile>,
    state: Option<SessionEditState>,
}

impl SessionDisplayWidget {
    pub fn new(session_file: Option<SessionFile>, state: Option<SessionEditState>) -> Self {
        Self {
            session_file,
            state,
        }
    }

    pub fn load_session_file(&mut self, session_file: SessionFile) {
        self.session_file = Some(session_file);
    }

    pub fn take_session_file(&mut self) -> Option<SessionFile> {
        self.session_file.take()
    }

    pub fn reset_session_file(&mut self) {
        self.session_file = None;
    }

    pub fn initiate_edit_state(&mut self) {
        self.state = Some(SessionEditState::default());
    }

    pub fn reset_edit_state(&mut self) {
        self.state = None;
    }

    pub fn select_next_entry(&mut self) {
        let Some(edit_state) = &mut self.state else {
            return ();
        };
        let Some(session_file) = &mut self.session_file else {
            return ();
        };
        match edit_state.entry {
            SessionEntry::NonSet(NonSetEntry::Title) => {
                edit_state.entry = SessionEntry::Set(SetEntry::StartSet);
            }
            SessionEntry::Set(SetEntry::StartSet) => {
                edit_state.entry = SessionEntry::Set(SetEntry::Set(0));
            }
            SessionEntry::Set(SetEntry::Set(idx)) => {
                if idx == session_file.get_session().get_setblock().get_sets().len() - 1 {
                    edit_state.entry = SessionEntry::Set(SetEntry::EndSet);
                } else {
                    edit_state.entry = SessionEntry::Set(SetEntry::Set(idx + 1));
                }
            }
            SessionEntry::Set(SetEntry::EndSet) => {
                edit_state.entry = SessionEntry::NonSet(NonSetEntry::Repeat);
            }
            SessionEntry::NonSet(NonSetEntry::Repeat) => {
                edit_state.entry = SessionEntry::Set(SetEntry::Intermission);
            }
            SessionEntry::Set(SetEntry::Intermission) => {
                edit_state.entry = SessionEntry::NonSet(NonSetEntry::Title);
            }
        }
    }

    pub fn select_previous_entry(&mut self) {
        let Some(edit_state) = &mut self.state else {
            return ();
        };
        let Some(session_file) = &mut self.session_file else {
            return ();
        };
        match edit_state.entry {
            SessionEntry::NonSet(NonSetEntry::Title) => {
                edit_state.entry = SessionEntry::Set(SetEntry::Intermission);
            }
            SessionEntry::Set(SetEntry::StartSet) => {
                edit_state.entry = SessionEntry::NonSet(NonSetEntry::Title);
            }
            SessionEntry::Set(SetEntry::Set(idx)) => {
                if idx == 0 {
                    edit_state.entry = SessionEntry::Set(SetEntry::StartSet);
                } else {
                    edit_state.entry = SessionEntry::Set(SetEntry::Set(idx - 1));
                }
            }
            SessionEntry::Set(SetEntry::EndSet) => {
                edit_state.entry = SessionEntry::Set(SetEntry::Set(
                    session_file.get_session().get_setblock().get_sets().len() - 1,
                ));
            }
            SessionEntry::NonSet(NonSetEntry::Repeat) => {
                edit_state.entry = SessionEntry::Set(SetEntry::EndSet);
            }
            SessionEntry::Set(SetEntry::Intermission) => {
                edit_state.entry = SessionEntry::NonSet(NonSetEntry::Repeat);
            }
        }
    }

    pub fn toggle_set_edit_field(&mut self) {
        if let Some(state) = &mut self.state {
            match state.field {
                SetField::Name => {
                    state.field = SetField::Duration;
                }
                SetField::Duration => {
                    state.field = SetField::Name;
                }
            }
        }
    }
}
