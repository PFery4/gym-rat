use ratatui::widgets::ListState;
use std::path::PathBuf;

pub mod events;
pub mod ui;

#[derive(Debug)]
pub struct ScheduleSelectionScreen {
    pub schedule_files: Vec<PathBuf>,
    pub list_state: ListState,
}

impl ScheduleSelectionScreen {
    pub fn new(schedule_files: Vec<PathBuf>) -> Self {
        Self {
            schedule_files,
            list_state: ListState::default().with_selected(Some(0)),
        }
    }
}
