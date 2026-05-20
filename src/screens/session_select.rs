use ratatui::widgets::ListState;
use std::path::PathBuf;

pub mod events;
pub mod ui;

#[derive(Debug)]
pub struct SessionSelectScreen {
    pub session_files: Vec<PathBuf>,
    pub list_state: ListState,
}

impl SessionSelectScreen {
    pub fn new(session_files: Vec<PathBuf>) -> Self {
        Self {
            session_files,
            list_state: ListState::default().with_selected(Some(0)),
        }
    }
}
