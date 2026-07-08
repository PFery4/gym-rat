use std::path::{Path, PathBuf};

use crate::session::{Session, session_file};

pub mod event_handling;
pub mod input_parsing;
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

#[derive(Debug)]
pub struct SessionDisplayWidget {
    file_path: Option<PathBuf>,
    session: Option<Session>,
    state: Option<SessionEditState>,
}

impl Default for SessionDisplayWidget {
    fn default() -> Self {
        Self {
            file_path: None,
            session: None,
            state: None,
        }
    }
}

impl SessionDisplayWidget {
    pub fn new(
        file_path: Option<PathBuf>,
        session: Option<Session>,
        state: Option<SessionEditState>,
    ) -> Self {
        Self {
            file_path,
            session,
            state,
        }
    }

    pub fn get_file_path(&self) -> Option<&Path> {
        self.file_path.as_ref().map(|v| &**v)
    }

    pub fn set_file_path(&mut self, file_path: Option<&Path>) {
        self.file_path = file_path.map(|v| v.to_path_buf());
    }

    pub fn get_session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    pub fn get_mut_session(&mut self) -> Option<&mut Session> {
        self.session.as_mut()
    }

    pub fn set_session(&mut self, session: Session) {
        self.session = Some(session);
    }

    pub fn get_title(&self) -> Option<String> {
        self.file_path
            .as_ref()
            .map(|v| session_file::get_file_name(v).expect("Failed to get file name"))
    }

    pub fn initiate_edit_state(&mut self) {
        self.state = Some(SessionEditState::default());
    }

    pub fn reset_edit_state(&mut self) {
        self.state = None;
    }

    pub fn load_session_file(&mut self, file_path: &Path) {
        self.set_file_path(Some(file_path));
        self.set_session(Session::try_from(file_path).expect("todo: improve this."));
    }

    pub fn select_next_entry(&mut self) {
        let Some(edit_state) = &mut self.state else {
            return ();
        };
        let Some(session) = &mut self.session else {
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
                if idx == session.get_setblock().get_sets().len() - 1 {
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
        let Some(session) = &mut self.session else {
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
                edit_state.entry =
                    SessionEntry::Set(SetEntry::Set(session.get_setblock().get_sets().len() - 1));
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
