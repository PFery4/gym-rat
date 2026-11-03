use std::path::{Path, PathBuf};

use color_eyre::eyre;

use crate::session::{session_file::SessionFile, set::Set};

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

impl SessionEditState {
    pub fn select_next_entry(&mut self, session_sets: &Vec<Set>) {
        match self.entry {
            SessionEntry::NonSet(NonSetEntry::Title) => {
                self.entry = SessionEntry::Set(SetEntry::StartSet);
            }
            SessionEntry::Set(SetEntry::StartSet) => {
                self.entry = SessionEntry::Set(SetEntry::Set(0));
            }
            SessionEntry::Set(SetEntry::Set(idx)) => {
                if idx == session_sets.len() - 1 {
                    self.entry = SessionEntry::NonSet(NonSetEntry::Repeat);
                } else {
                    self.entry = SessionEntry::Set(SetEntry::Set(idx + 1));
                }
            }
            SessionEntry::NonSet(NonSetEntry::Repeat) => {
                self.entry = SessionEntry::Set(SetEntry::Intermission);
            }
            SessionEntry::Set(SetEntry::Intermission) => {
                self.entry = SessionEntry::Set(SetEntry::EndSet);
            }
            SessionEntry::Set(SetEntry::EndSet) => {
                self.entry = SessionEntry::NonSet(NonSetEntry::Title);
            }
        }
    }

    pub fn select_previous_entry(&mut self, session_sets: &Vec<Set>) {
        match self.entry {
            SessionEntry::NonSet(NonSetEntry::Title) => {
                self.entry = SessionEntry::Set(SetEntry::EndSet);
            }
            SessionEntry::Set(SetEntry::StartSet) => {
                self.entry = SessionEntry::NonSet(NonSetEntry::Title);
            }
            SessionEntry::Set(SetEntry::Set(idx)) => {
                if idx == 0 {
                    self.entry = SessionEntry::Set(SetEntry::StartSet);
                } else {
                    self.entry = SessionEntry::Set(SetEntry::Set(idx - 1));
                }
            }
            SessionEntry::NonSet(NonSetEntry::Repeat) => {
                self.entry = SessionEntry::Set(SetEntry::Set(session_sets.len() - 1));
            }
            SessionEntry::Set(SetEntry::Intermission) => {
                self.entry = SessionEntry::NonSet(NonSetEntry::Repeat);
            }
            SessionEntry::Set(SetEntry::EndSet) => {
                self.entry = SessionEntry::Set(SetEntry::Intermission);
            }
        }
    }

    pub fn toggle_set_field(&mut self) {
        match self.field {
            SetField::Name => self.field = SetField::Duration,
            SetField::Duration => self.field = SetField::Name,
        }
    }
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
pub enum ErrorWarning {
    RepeatError,
    DurationError,
}

#[derive(Debug, Default)]
pub struct SessionEditWidget {
    session_file: Option<SessionFile>,
    saved_session_file: Option<PathBuf>,
    state: Option<SessionEditState>,
    show_error_warning: Option<ErrorWarning>,
}

impl SessionEditWidget {
    fn session_file_is_saved(&self) -> bool {
        match (&self.session_file, &self.saved_session_file) {
            (Some(session_file), Some(file_path)) => session_file.matches_filepath(&file_path),
            (_, _) => false,
        }
    }

    pub fn load_session_file(&mut self, session_file: SessionFile) {
        self.session_file = Some(session_file);
    }

    pub fn load_session_file_from_path(&mut self, file_path: &Path) -> eyre::Result<()> {
        let session_file = SessionFile::try_from(file_path)?;

        self.saved_session_file = Some(file_path.to_path_buf());
        self.session_file = Some(session_file);
        Ok(())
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
        if let (Some(edit_state), Some(session_file)) = (&mut self.state, &self.session_file) {
            edit_state.select_next_entry(session_file.get_session().get_setblock().get_sets());
        }
    }

    pub fn select_previous_entry(&mut self) {
        if let (Some(edit_state), Some(session_file)) = (&mut self.state, &self.session_file) {
            edit_state.select_previous_entry(session_file.get_session().get_setblock().get_sets());
        }
    }

    pub fn toggle_set_edit_field(&mut self) {
        if let Some(state) = &mut self.state {
            state.toggle_set_field();
        }
    }
}
