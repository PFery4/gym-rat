use std::path::{Path, PathBuf};

use color_eyre::eyre;

use crate::session::session_file::SessionFile;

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
    fn next(&self, n_sets: usize) -> Self {
        match self {
            Self::NonSet(NonSetEntry::Title) => Self::Set(SetEntry::StartSet),
            Self::Set(SetEntry::StartSet) => Self::Set(SetEntry::Set(0)),
            Self::Set(SetEntry::Set(idx)) => {
                if *idx == n_sets - 1 {
                    Self::NonSet(NonSetEntry::Repeat)
                } else {
                    Self::Set(SetEntry::Set(idx + 1))
                }
            }
            Self::NonSet(NonSetEntry::Repeat) => Self::Set(SetEntry::Intermission),
            Self::Set(SetEntry::Intermission) => Self::Set(SetEntry::EndSet),
            Self::Set(SetEntry::EndSet) => Self::NonSet(NonSetEntry::Title),
        }
    }

    fn prev(&self, n_sets: usize) -> Self {
        match self {
            Self::NonSet(NonSetEntry::Title) => Self::Set(SetEntry::EndSet),
            Self::Set(SetEntry::StartSet) => Self::NonSet(NonSetEntry::Title),
            Self::Set(SetEntry::Set(idx)) => {
                if *idx == 0 {
                    Self::Set(SetEntry::StartSet)
                } else {
                    Self::Set(SetEntry::Set(idx - 1))
                }
            }
            Self::NonSet(NonSetEntry::Repeat) => Self::Set(SetEntry::Set(n_sets - 1)),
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

#[derive(Debug, Default)]
pub struct SessionEditState {
    entry: SessionEntry,
    field: SetField,
    buffer: Option<String>,
}

impl SessionEditState {
    pub fn select_next_entry(&mut self, n_session_sets: usize) {
        self.entry = self.entry.next(n_session_sets);
    }

    pub fn select_previous_entry(&mut self, n_session_sets: usize) {
        self.entry = self.entry.prev(n_session_sets);
    }

    pub fn toggle_set_field(&mut self) {
        self.field = self.field.toggle();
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
            edit_state
                .select_next_entry(session_file.get_session().get_setblock().get_sets().len());
        }
    }

    pub fn select_previous_entry(&mut self) {
        if let (Some(edit_state), Some(session_file)) = (&mut self.state, &self.session_file) {
            edit_state
                .select_previous_entry(session_file.get_session().get_setblock().get_sets().len());
        }
    }

    pub fn toggle_set_edit_field(&mut self) {
        if let Some(state) = &mut self.state {
            state.toggle_set_field();
        }
    }
}
