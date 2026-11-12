use crate::{
    config::directories_config::DirectoriesConfig,
    session::{session_file::SessionFile, session_title::SessionTitle},
};
use color_eyre::eyre;
use ratatui::widgets::ListState;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub mod event_handling;
mod ui;

#[derive(Debug, Default)]
enum SessionListState {
    #[default]
    BrowseSessionList,
    DefaultSession,
    DeleteSessionPopup,
}

#[derive(Debug)]
pub struct SessionListWidget {
    dir_config: DirectoriesConfig,
    session_files: Vec<PathBuf>,
    session_list_state: ListState,
    state: SessionListState,
}

impl SessionListWidget {
    pub fn get_list_state(&self) -> &ListState {
        &self.session_list_state
    }

    pub fn get_dir_config(&self) -> &DirectoriesConfig {
        &self.dir_config
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = self.dir_config.list_valid_session_files()?;
        self.session_list_state = ListState::default();
        Ok(())
    }

    pub fn get_selected_session_file_path(&self) -> Option<&Path> {
        match self.state {
            SessionListState::DefaultSession => {
                Some(self.dir_config.get_default_session_filepath())
            }
            _ => self
                .session_list_state
                .selected()
                .map(|idx| self.session_files[idx].as_path()),
        }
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
        self.session_list_state.select(index);
    }

    pub fn select_next_session(&mut self) {
        self.state = match (&self.state, self.session_list_state.selected()) {
            (SessionListState::BrowseSessionList, None) => {
                if self.session_files.len() != 0 {
                    self.session_list_state.select_first();
                }
                SessionListState::BrowseSessionList
            }
            (SessionListState::BrowseSessionList, Some(index)) => {
                if index == self.session_files.len() - 1 {
                    self.session_list_state.select(None);
                    SessionListState::DefaultSession
                } else {
                    self.session_list_state.select_next();
                    SessionListState::BrowseSessionList
                }
            }
            (SessionListState::DefaultSession, _) => {
                self.session_list_state.select(Some(0));
                SessionListState::BrowseSessionList
            }
            (SessionListState::DeleteSessionPopup, _) => SessionListState::DeleteSessionPopup,
        };
    }

    pub fn select_previous_session(&mut self) {
        self.state = match (&self.state, self.session_list_state.selected()) {
            (SessionListState::BrowseSessionList, None) => SessionListState::DefaultSession,
            (SessionListState::BrowseSessionList, Some(index)) => {
                if index == 0 {
                    self.session_list_state.select(None);
                    SessionListState::DefaultSession
                } else {
                    self.session_list_state.select_previous();
                    SessionListState::BrowseSessionList
                }
            }
            (SessionListState::DefaultSession, _) => {
                self.session_list_state
                    .select(Some(self.session_files.len() - 1));
                SessionListState::BrowseSessionList
            }
            (SessionListState::DeleteSessionPopup, _) => SessionListState::DeleteSessionPopup,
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

impl TryFrom<&DirectoriesConfig> for SessionListWidget {
    type Error = eyre::Report;

    fn try_from(value: &DirectoriesConfig) -> Result<Self, Self::Error> {
        Ok(Self {
            dir_config: value.clone(),
            session_files: value.list_valid_session_files()?,
            session_list_state: ListState::default(),
            state: SessionListState::default(),
        })
    }
}
