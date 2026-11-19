use std::path::Path;

use color_eyre::eyre;

use crate::session::{
    session_file::{SessionFile, SessionFileID},
    session_file_handler::{SessionContainer, SessionFileWriter},
};

pub mod event_handling;
pub mod ui;

#[derive(Debug, Default)]
pub enum SetField {
    #[default]
    Name,
    Duration,
}

impl SetField {
    fn toggle(&self) -> Self {
        match self {
            Self::Name => Self::Duration,
            Self::Duration => Self::Name,
        }
    }
}

#[derive(Debug)]
pub enum SetEntry {
    StartSet,
    EndSet,
    Set(usize),
    Intermission,
}

#[derive(Debug, Default)]
pub enum NonSetEntry {
    #[default]
    Title,
    Repeat,
}

#[derive(Debug)]
pub enum SessionEntry {
    Set(SetEntry),
    NonSet(NonSetEntry),
}

impl SessionEntry {
    fn next(&self, session_file: &SessionFile) -> Self {
        match self {
            Self::NonSet(NonSetEntry::Title) => Self::Set(SetEntry::StartSet),
            Self::Set(SetEntry::StartSet) => Self::Set(SetEntry::Set(0)),
            Self::Set(SetEntry::Set(idx)) => {
                if *idx == session_file.get_session().get_setblock().get_sets().len() - 1 {
                    Self::NonSet(NonSetEntry::Repeat)
                } else {
                    Self::Set(SetEntry::Set(idx + 1))
                }
            }
            Self::NonSet(NonSetEntry::Repeat) => Self::Set(SetEntry::Intermission),
            Self::Set(SetEntry::Intermission) => Self::Set(SetEntry::EndSet),
            Self::Set(SetEntry::EndSet) => match session_file.get_id() {
                SessionFileID::CustomSessionFile(_) => Self::NonSet(NonSetEntry::Title),
                SessionFileID::DefaultSessionFile => Self::Set(SetEntry::StartSet),
            },
        }
    }

    fn prev(&self, session_file: &SessionFile) -> Self {
        match self {
            Self::NonSet(NonSetEntry::Title) => Self::Set(SetEntry::EndSet),
            Self::Set(SetEntry::StartSet) => match session_file.get_id() {
                SessionFileID::CustomSessionFile(_) => Self::NonSet(NonSetEntry::Title),
                SessionFileID::DefaultSessionFile => Self::Set(SetEntry::EndSet),
            },
            Self::Set(SetEntry::Set(idx)) => {
                if *idx == 0 {
                    Self::Set(SetEntry::StartSet)
                } else {
                    Self::Set(SetEntry::Set(idx - 1))
                }
            }
            Self::NonSet(NonSetEntry::Repeat) => Self::Set(SetEntry::Set(
                session_file.get_session().get_setblock().get_sets().len() - 1,
            )),
            Self::Set(SetEntry::Intermission) => Self::NonSet(NonSetEntry::Repeat),
            Self::Set(SetEntry::EndSet) => Self::Set(SetEntry::Intermission),
        }
    }
}

impl Default for SessionEntry {
    fn default() -> Self {
        Self::NonSet(NonSetEntry::default())
    }
}

#[derive(Debug)]
pub struct SessionEditState {
    entry: SessionEntry,
    field: SetField,
    buffer: Option<String>,
}

impl SessionEditState {
    pub fn select_next_entry(&mut self, session_file: &SessionFile) {
        self.entry = self.entry.next(session_file);
    }

    pub fn select_previous_entry(&mut self, session_file: &SessionFile) {
        self.entry = self.entry.prev(session_file);
    }

    pub fn toggle_set_field(&mut self) {
        self.field = self.field.toggle();
    }
}

impl From<&SessionFileID> for SessionEditState {
    fn from(value: &SessionFileID) -> Self {
        let entry = match value {
            SessionFileID::CustomSessionFile(_) => SessionEntry::NonSet(NonSetEntry::Title),
            SessionFileID::DefaultSessionFile => SessionEntry::Set(SetEntry::StartSet),
        };
        Self {
            entry,
            field: SetField::default(),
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
    // saved_session_file: Option<PathBuf>,
    state: Option<SessionEditState>,
    show_error_warning: Option<ErrorWarning>,
}

impl SessionEditWidget {
    fn session_file_is_saved(&self) -> bool {
        match &self.session_file {
            Some(session_file) => session_file.is_saved(),
            _ => false,
        }
    }

    pub fn load_session_file(&mut self, session_file: SessionFile) {
        self.session_file = Some(session_file);
    }

    pub fn load_session_file_from_path(&mut self, file_path: &Path) -> eyre::Result<()> {
        self.session_file = Some(SessionFile::try_from(file_path)?);
        Ok(())
    }

    pub fn reset_session_file(&mut self) {
        self.session_file = None;
    }

    pub fn initiate_edit_state(&mut self) {
        if let Some(session_file) = &self.session_file {
            self.state = Some(SessionEditState::from(session_file.get_id()))
        }
    }

    pub fn reset_edit_state(&mut self) {
        self.state = None;
    }

    pub fn select_next_entry(&mut self) {
        if let (Some(edit_state), Some(session_file)) = (&mut self.state, &self.session_file) {
            edit_state.select_next_entry(session_file);
        }
    }

    pub fn select_previous_entry(&mut self) {
        if let (Some(edit_state), Some(session_file)) = (&mut self.state, &self.session_file) {
            edit_state.select_previous_entry(session_file);
        }
    }

    pub fn toggle_set_edit_field(&mut self) {
        if let Some(state) = &mut self.state {
            state.toggle_set_field();
        }
    }
}
