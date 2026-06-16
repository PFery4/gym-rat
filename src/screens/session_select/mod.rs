use color_eyre::eyre;
use ratatui::widgets::ListState;
use std::path::{Path, PathBuf};

use crate::{app::parse::list_valid_session_files, session::Session};

pub mod event_handling;
pub mod ui;

#[derive(Debug)]
pub enum SessionEditState {
    Title,
    StartSet,
    Set(usize),
    EndSet,
    Repeat,
    Intermission,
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
}

impl SessionSelectScreen {
    pub fn new(session_files: Vec<PathBuf>) -> eyre::Result<Self> {
        let session = Session::try_from(session_files[0].as_path())?;
        Ok(Self {
            session_files,
            list_state: ListState::default().with_selected(Some(0)),
            state: ScreenState::Default,
            selected_session: session,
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
        match &self.state {
            ScreenState::SessionEdit(edit_state) => match edit_state {
                SessionEditState::Title => {
                    self.state = ScreenState::SessionEdit(SessionEditState::StartSet)
                }
                SessionEditState::StartSet => {
                    self.state = ScreenState::SessionEdit(SessionEditState::Set(0))
                }
                SessionEditState::Set(idx) => {
                    if *idx == self.get_selected_session().get_setblock().get_sets().len() - 1 {
                        self.state = ScreenState::SessionEdit(SessionEditState::EndSet)
                    } else {
                        self.state = ScreenState::SessionEdit(SessionEditState::Set(idx + 1))
                    }
                }
                SessionEditState::EndSet => {
                    self.state = ScreenState::SessionEdit(SessionEditState::Repeat)
                }
                SessionEditState::Repeat => {
                    self.state = ScreenState::SessionEdit(SessionEditState::Intermission)
                }
                SessionEditState::Intermission => {
                    self.state = ScreenState::SessionEdit(SessionEditState::Title)
                }
            },
            _ => return Err(eyre::eyre!("self.state should be a SessionEdit variant.")),
        }
        Ok(())
    }

    pub fn cycle_edit_field_previous(&mut self) -> eyre::Result<()> {
        match &self.state {
            ScreenState::SessionEdit(edit_state) => match edit_state {
                SessionEditState::Title => {
                    self.state = ScreenState::SessionEdit(SessionEditState::Intermission)
                }
                SessionEditState::StartSet => {
                    self.state = ScreenState::SessionEdit(SessionEditState::Title)
                }
                SessionEditState::Set(idx) => {
                    if *idx == 0 {
                        self.state = ScreenState::SessionEdit(SessionEditState::StartSet)
                    } else {
                        self.state = ScreenState::SessionEdit(SessionEditState::Set(idx - 1))
                    }
                }
                SessionEditState::EndSet => {
                    self.state = ScreenState::SessionEdit(SessionEditState::Set(
                        self.get_selected_session().get_setblock().get_sets().len() - 1,
                    ))
                }
                SessionEditState::Repeat => {
                    self.state = ScreenState::SessionEdit(SessionEditState::EndSet)
                }
                SessionEditState::Intermission => {
                    self.state = ScreenState::SessionEdit(SessionEditState::Repeat)
                }
            },
            _ => return Err(eyre::eyre!("self.state should be a SessionEdit variant.")),
        }
        Ok(())
    }
}
