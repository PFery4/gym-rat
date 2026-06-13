use color_eyre::eyre;
use ratatui::widgets::ListState;
use std::path::{Path, PathBuf};

use crate::{app::parse::list_valid_session_files, session::Session};

pub mod event_handling;
pub mod ui;

#[derive(Debug)]
pub enum ScreenState {
    Default,
    DeletePopup,
    SessionEdit,
}

#[derive(Debug)]
pub struct SessionSelectScreen {
    session_files: Vec<PathBuf>,
    list_state: ListState,
    state: ScreenState,
    selected_session: Option<Session>,
}

impl SessionSelectScreen {
    pub fn new(session_files: Vec<PathBuf>) -> eyre::Result<Self> {
        let mut session_select_screen = Self {
            session_files,
            list_state: ListState::default().with_selected(Some(0)),
            state: ScreenState::Default,
            selected_session: None,
        };
        session_select_screen.update_selected_session()?;
        Ok(session_select_screen)
    }

    pub fn get_selected_session(&self) -> &Option<Session> {
        &self.selected_session
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = list_valid_session_files()?;
        Ok(())
    }

    pub fn update_selected_session(&mut self) -> eyre::Result<()> {
        self.selected_session = Some(Session::try_from(self.get_selected_session_file())?);
        Ok(())
    }

    pub fn get_selected_session_file(&self) -> &Path {
        self.session_files[self
            .list_state
            .selected()
            .expect("self.list_state always has an item selected.")]
        .as_path()
    }

    pub fn select_next(&mut self) -> eyre::Result<()> {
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

    pub fn select_previous(&mut self) -> eyre::Result<()> {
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
}
