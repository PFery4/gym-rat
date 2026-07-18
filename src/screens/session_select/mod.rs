use color_eyre::eyre::{self, OptionExt};
use ratatui::widgets::ListState;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    app::parse::list_valid_session_files, config::directories_config::DirectoriesConfig,
    screens::session_select::editable_session_display_widget::SessionDisplayWidget,
    session::session_file,
};

pub mod editable_session_display_widget;
pub mod event_handling;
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
    session_files: Vec<PathBuf>,
    list_state: ListState,
    state: ScreenState,
    session_display_widget: SessionDisplayWidget,
    directory: PathBuf,
    default_session_file: PathBuf,
    pub show_hints: bool,
}

impl SessionSelectScreen {
    pub fn try_new(dir_config: &DirectoriesConfig) -> eyre::Result<Self> {
        Ok(Self {
            session_files: list_valid_session_files(dir_config.get_data_dir())?,
            list_state: ListState::default(),
            state: ScreenState::default(),
            session_display_widget: SessionDisplayWidget::default(),
            directory: dir_config.get_data_dir().to_path_buf(),
            default_session_file: dir_config.get_default_session_filepath(),
            show_hints: false,
        })
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = list_valid_session_files(&self.directory)?;
        self.list_state = ListState::default();
        Ok(())
    }

    pub fn update_session_display_widget(&mut self) {
        let selected_file = self
            .get_selected_session_file()
            .map(|item| item.to_path_buf());
        if let Some(file) = selected_file {
            self.session_display_widget.load_session_file(&file);
        }
    }

    pub fn get_selected_session_file(&self) -> Option<&Path> {
        self.list_state
            .selected()
            .map(|idx| self.session_files[idx].as_path())
    }

    pub fn get_session_file_index(&self, file_name: &str) -> Option<usize> {
        let file_path = session_file::get_file_path(file_name, &self.directory)
            .expect("Failed to get file path");
        self.session_files
            .iter()
            .position(|elem| *elem == file_path)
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
        self.update_session_display_widget();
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
        self.update_session_display_widget();
    }

    pub fn save_session_to_file(&mut self) -> eyre::Result<()> {
        let selected_file = self.get_selected_session_file();
        let session_title = self
            .session_display_widget
            .get_title()
            .ok_or_eyre("Fail to save session: Session Display Widget has no title set")?;

        if let Some(file_path) = selected_file {
            let selected_file_title = session_file::get_file_title(file_path)?;
            if session_title != &selected_file_title {
                fs::remove_file(file_path)?;
            }
        };

        let save_path = session_file::get_file_path(session_title.get_value(), &self.directory)?;
        let session = self.session_display_widget.get_session().ok_or_eyre(
            "Failed to save session: Session Display Widget currently doesn't hold a session",
        )?;
        let toml_table = toml_edit::Table::from(session);
        let toml_doc = toml_edit::DocumentMut::from(toml_table);
        let table_string = toml_doc.to_string();

        fs::write(save_path, table_string)?;

        self.session_files = list_valid_session_files(&self.directory)?;
        let index = self
            .get_session_file_index(session_title.get_value())
            .ok_or_eyre(
                "A file has been saved with the new title \
                and the list of session files has been updated: \
                finding a valid session file index should not fail.",
            )?;
        self.list_state.select(Some(index));

        Ok(())
    }
}
