use crate::{
    config::directories_config::DirectoriesConfig,
    session::{
        session_file::{SessionFile, SessionFileID},
        session_file_handler::SessionFileWriter,
    },
};
use color_eyre::eyre;
use ratatui::widgets::ListState;
use std::fs;

pub mod event_handling;
mod ui;

#[derive(Debug, Default)]
pub enum SessionListState {
    #[default]
    BrowseSessionList,
    DefaultSession,
}

#[derive(Debug)]
pub struct SessionListWidget {
    dir_config: DirectoriesConfig,
    session_files: Vec<SessionFile>,
    default_session_file: SessionFile,
    session_list_state: ListState,
    state: SessionListState,
    delete_session_popup: bool,
}

impl SessionListWidget {
    pub fn get_list_state(&self) -> &ListState {
        &self.session_list_state
    }

    pub fn get_dir_config(&self) -> &DirectoriesConfig {
        &self.dir_config
    }

    pub fn get_state(&self) -> &SessionListState {
        &self.state
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = self.dir_config.list_valid_session_files()?;
        self.session_list_state = ListState::default();
        Ok(())
    }

    pub fn get_selected_session_file(&self) -> Option<&SessionFile> {
        match self.state {
            SessionListState::DefaultSession => Some(&self.default_session_file),
            _ => self
                .session_list_state
                .selected()
                .map(|idx| &self.session_files[idx]),
        }
    }

    fn get_session_file_index(&self, session_file: &SessionFile) -> Option<usize> {
        self.session_files
            .iter()
            .position(|elem| *elem == *session_file)
    }

    pub fn select_session_file(&mut self, session_file: &SessionFile) {
        self.session_list_state
            .select(self.get_session_file_index(session_file));
        self.state = match session_file.get_id() {
            SessionFileID::DefaultSessionFile => SessionListState::DefaultSession,
            SessionFileID::CustomSessionFile(_) => SessionListState::BrowseSessionList,
        };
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
        }
    }

    pub fn save_session_to_file(&mut self, session_file: &SessionFile) -> eyre::Result<()> {
        if let SessionListState::BrowseSessionList = self.state
            && let Some(selected_session_file) = self.get_selected_session_file()
            && session_file.get_id() != selected_session_file.get_id()
        {
            fs::remove_file(selected_session_file.file_path())?;
        };

        session_file.try_save()?;
        Ok(())
    }
}

impl TryFrom<&DirectoriesConfig> for SessionListWidget {
    type Error = eyre::Report;

    fn try_from(value: &DirectoriesConfig) -> Result<Self, Self::Error> {
        Ok(Self {
            dir_config: value.clone(),
            session_files: value.list_valid_session_files()?,
            default_session_file: value.get_default_session_file()?,
            session_list_state: ListState::default(),
            state: SessionListState::default(),
            delete_session_popup: false,
        })
    }
}
