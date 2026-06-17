use color_eyre::eyre;
use ratatui::widgets::ListState;
use std::path::{Path, PathBuf};

use crate::{app::parse::list_valid_session_files, session::Session};

pub mod event_handling;
pub mod ui;

#[derive(Debug)]
pub enum SetEditField {
    Name,
    Duration,
}

#[derive(Debug)]
pub enum SessionEditField {
    Title,
    StartSet(SetEditField),
    Set(usize, SetEditField),
    EndSet(SetEditField),
    Repeat,
    Intermission(SetEditField),
}

#[derive(Debug)]
pub struct SessionEditState {
    field: SessionEditField,
    buffer: Option<String>,
}

impl Default for SessionEditState {
    fn default() -> Self {
        Self {
            field: SessionEditField::Title,
            buffer: None,
        }
    }
}

#[derive(Debug)]
pub enum ScreenState {
    Default,
    DeletePopup,
    SessionEdit(SessionEditState),
}

#[derive(Debug)]
pub struct SessionSelectScreen {
    session_files: Vec<PathBuf>,
    list_state: ListState,
    state: ScreenState,
    selected_session: Session,
    pub show_hints: bool,
}

impl SessionSelectScreen {
    pub fn new(session_files: Vec<PathBuf>) -> eyre::Result<Self> {
        let session = Session::try_from(session_files[0].as_path())?;
        Ok(Self {
            session_files,
            list_state: ListState::default().with_selected(Some(0)),
            state: ScreenState::Default,
            selected_session: session,
            show_hints: false,
        })
    }

    pub fn get_selected_session(&self) -> &Session {
        &self.selected_session
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = list_valid_session_files()?;
        Ok(())
    }

    pub fn update_selected_session(&mut self) -> eyre::Result<()> {
        self.selected_session = Session::try_from(self.get_selected_session_file())?;
        Ok(())
    }

    pub fn get_selected_session_file(&self) -> &Path {
        self.session_files[self
            .list_state
            .selected()
            .expect("self.list_state always has an item selected.")]
        .as_path()
    }

    pub fn get_selected_session_title(&self) -> String {
        self.get_selected_session_file()
            .file_prefix()
            .expect("Session file names should always have a valid file prefix.")
            .to_owned()
            .into_string()
            .expect("String conversion should never fail.")
    }

    pub fn select_next_session(&mut self) -> eyre::Result<()> {
        let index = self
            .list_state
            .selected()
            .expect("self.list_state always has an item selected.");
        if index == self.session_files.len() - 1 {
            *self.list_state.selected_mut() = Some(0);
        } else {
            *self.list_state.selected_mut() = Some(index + 1);
        }
        self.update_selected_session()?;
        Ok(())
    }

    pub fn select_previous_session(&mut self) -> eyre::Result<()> {
        let index = self
            .list_state
            .selected()
            .expect("self.list_state always has an item selected.");
        if index == 0 {
            *self.list_state.selected_mut() = Some(self.session_files.len() - 1);
        } else {
            *self.list_state.selected_mut() = Some(index - 1);
        }
        self.update_selected_session()?;
        Ok(())
    }

    pub fn cycle_edit_field_next(&mut self) -> eyre::Result<()> {
        let num_sets = self.get_selected_session().get_setblock().get_sets().len();
        let ScreenState::SessionEdit(session_edit_state) = &mut self.state else {
            return Err(eyre::eyre!(
                "self.state should be a ScreenState::SessionEdit(SessionEditState())."
            ));
        };
        match session_edit_state.field {
            SessionEditField::Title => {
                session_edit_state.field = SessionEditField::StartSet(SetEditField::Name);
            }
            SessionEditField::StartSet(_) => {
                session_edit_state.field = SessionEditField::Set(0, SetEditField::Name);
            }
            SessionEditField::Set(idx, _) => {
                if idx == num_sets - 1 {
                    session_edit_state.field = SessionEditField::EndSet(SetEditField::Name);
                } else {
                    session_edit_state.field = SessionEditField::Set(idx + 1, SetEditField::Name);
                }
            }
            SessionEditField::EndSet(_) => {
                session_edit_state.field = SessionEditField::Repeat;
            }
            SessionEditField::Repeat => {
                session_edit_state.field = SessionEditField::Intermission(SetEditField::Name);
            }
            SessionEditField::Intermission(_) => {
                session_edit_state.field = SessionEditField::Title;
            }
        }
        Ok(())
    }

    pub fn cycle_edit_field_previous(&mut self) -> eyre::Result<()> {
        let num_sets = self.get_selected_session().get_setblock().get_sets().len();
        let ScreenState::SessionEdit(session_edit_state) = &mut self.state else {
            return Err(eyre::eyre!(
                "self.state should be a ScreenState::SessionEdit(SessionEditState())."
            ));
        };
        match session_edit_state.field {
            SessionEditField::Title => {
                session_edit_state.field = SessionEditField::Intermission(SetEditField::Name);
            }
            SessionEditField::StartSet(_) => {
                session_edit_state.field = SessionEditField::Title;
            }
            SessionEditField::Set(idx, _) => {
                if idx == 0 {
                    session_edit_state.field = SessionEditField::StartSet(SetEditField::Name);
                } else {
                    session_edit_state.field = SessionEditField::Set(idx - 1, SetEditField::Name);
                }
            }
            SessionEditField::EndSet(_) => {
                session_edit_state.field = SessionEditField::Set(num_sets - 1, SetEditField::Name);
            }
            SessionEditField::Repeat => {
                session_edit_state.field = SessionEditField::EndSet(SetEditField::Name);
            }
            SessionEditField::Intermission(_) => {
                session_edit_state.field = SessionEditField::Repeat;
            }
        }
        Ok(())
    }
}
