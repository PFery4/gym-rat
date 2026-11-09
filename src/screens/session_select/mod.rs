use color_eyre::eyre::{self, Ok};
use ratatui::widgets::ListState;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    config::directories_config::DirectoriesConfig,
    screens::session_select::session_edit_widget::SessionEditWidget,
    session::{session_file::SessionFile, session_title::SessionTitle},
};

pub mod event_handling;
pub mod session_edit_widget;
pub mod ui;

#[derive(Debug, Default)]
pub enum ScreenState {
    #[default]
    Default,
    DeletePopup,
    SessionEdit,
}

#[derive(Debug)]
pub struct SessionSelectScreen {
    dir_config: DirectoriesConfig,
    session_files: Vec<PathBuf>,
    list_state: ListState,
    state: ScreenState,
    session_edit_widget: SessionEditWidget,
    pub show_hints: bool,
}

impl SessionSelectScreen {
    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = self.dir_config.list_valid_session_files()?;
        self.list_state = ListState::default();
        Ok(())
    }

    pub fn load_selected_session_into_display_widget(&mut self) -> eyre::Result<()> {
        match self
            .list_state
            .selected()
            .map(|idx| self.session_files[idx].as_path())
        {
            Some(file_path) => {
                self.session_edit_widget
                    .load_session_file_from_path(file_path)?;
            }
            None => {
                self.session_edit_widget.reset_session_file();
            }
        }
        Ok(())
    }

    pub fn get_selected_session_file_path(&self) -> Option<&Path> {
        self.list_state
            .selected()
            .map(|idx| self.session_files[idx].as_path())
    }

    pub fn get_session_file_index(&self, session_title: &SessionTitle) -> Option<usize> {
        let file_path = self
            .dir_config
            .get_data_dir()
            .join(session_title.get_filename());
        self.session_files
            .iter()
            .position(|elem| *elem == file_path)
    }

    pub fn select_session_file(&mut self, session_file: &SessionFile) {
        let session_title = session_file.get_session_title();
        let index = self.get_session_file_index(session_title);
        self.list_state.select(index);
    }

    pub fn select_next_session(&mut self) {
        match self.list_state.selected() {
            None => {
                if self.session_files.len() != 0 {
                    self.list_state.select(Some(0));
                }
            }
            Some(index) => {
                self.list_state
                    .select(Some((index + 1) % self.session_files.len()));
            }
        }
    }

    pub fn select_previous_session(&mut self) {
        match self.list_state.selected() {
            None => {
                if self.session_files.len() != 0 {
                    self.list_state.select(Some(self.session_files.len() - 1));
                }
            }
            Some(index) => {
                let files_len = self.session_files.len();
                self.list_state
                    .select(Some((files_len + index - 1) % files_len));
            }
        }
    }

    pub fn save_session_to_file(&mut self, session_file: &SessionFile) -> eyre::Result<()> {
        if let Some(file_path) = self.get_selected_session_file_path() {
            let selected_session_file = SessionFile::try_from(file_path)?;
            if session_file.get_session_title() != selected_session_file.get_session_title() {
                fs::remove_file(file_path)?;
            }
        };

        session_file.save(self.dir_config.get_data_dir())?;
        Ok(())
    }
}

impl TryFrom<&DirectoriesConfig> for SessionSelectScreen {
    type Error = eyre::Report;

    fn try_from(value: &DirectoriesConfig) -> Result<Self, Self::Error> {
        Ok(Self {
            dir_config: value.clone(),
            session_files: value.list_valid_session_files()?,
            list_state: ListState::default(),
            state: ScreenState::default(),
            session_edit_widget: SessionEditWidget::default(),
            show_hints: false,
        })
    }
}
