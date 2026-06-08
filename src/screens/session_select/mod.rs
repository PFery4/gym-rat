use color_eyre::eyre;
use ratatui::widgets::ListState;
use std::path::PathBuf;

use crate::session::parse::list_valid_session_files;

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
    pub session_files: Vec<PathBuf>,
    pub list_state: ListState,
    pub state: ScreenState,
}

impl SessionSelectScreen {
    pub fn new(session_files: Vec<PathBuf>) -> Self {
        Self {
            session_files,
            list_state: ListState::default().with_selected(Some(0)),
            state: ScreenState::Default,
        }
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = list_valid_session_files()?;
        Ok(())
    }

    pub fn select_next(&mut self) -> () {
        if let Some(index) = self.list_state.selected() {
            if index == self.session_files.len() - 1 {
                *self.list_state.selected_mut() = Some(0);
            } else {
                *self.list_state.selected_mut() = Some(index + 1);
            }
        } else {
            panic!("We should always have an item selected");
        }
    }

    pub fn select_previous(&mut self) -> () {
        if let Some(index) = self.list_state.selected() {
            if index == 0 {
                *self.list_state.selected_mut() = Some(self.session_files.len() - 1);
            } else {
                *self.list_state.selected_mut() = Some(index - 1);
            }
        } else {
            panic!("We should always have an item selected");
        }
    }
}
